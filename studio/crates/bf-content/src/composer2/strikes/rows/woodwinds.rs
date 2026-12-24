//! The woodwinds and the bagpipes.

use bf_sound::voice::engine2::play::{Register, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{N, OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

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
/// A tug: its engine, a stroke; a rope that trembles; yanked home on it; iron on iron.
const TUFF: &[Way] = &[Way::Tongue(Technique::Breath), Way::Staccato];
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
/// Splinters down a glass neck; a lid that will not come off; a basket that hops; a question; a shrug.
const RATTLES: &[Way] = &[Way::Tech(Technique::Flutter), Way::Stop];
const ASKS: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.4, 0.9)];
const SHRUGS: &[Way] = &[Way::Slide(-300.0), Way::Hairpin(0.9, 0.2)];
/// A hand round a balloon; a hood that opens; a proud little hiss; chewing, and down it goes.
const CREAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(150.0), Way::Hairpin(0.4, 1.0)];
const HOOD: &[Way] = &[Way::Slide(200.0), Way::Hairpin(0.1, 1.0)];
const PROUD_HISS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.4, 1.0)];
const CHEWS: &[Way] = &[Way::Tech(Technique::Growl), Way::Staccato];
/// A spring that is wound; a cat that asks itself something; that pushes you; that slides on its belly; a wheel of tin.
const GROWS: &[Way] = &[Way::Wobble(120.0, 7.0), Way::Hairpin(0.1, 1.0)];
const HOLDS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(150.0),
    Way::Hairpin(0.3, 0.8),
];
const PUSHES: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(300.0),
    Way::Hairpin(0.4, 1.0),
];
const LICKS: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Slide(200.0)];
const BELLY: &[Way] = &[Way::Slide(-900.0), Way::Hairpin(1.0, 0.2)];
const WHIRR: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(200.0)];
/// Tuned: flat, sharp, and right; and thrown up, a slide whistle.
const FLAT_EEK: &[Way] = &[Way::Slide(-160.0), Way::Hairpin(1.0, 0.7)];
const SHARP_EEK: &[Way] = &[Way::Slide(160.0), Way::Hairpin(1.0, 0.7)];
const TOO_HIGH: &[Way] = &[Way::Slide(1400.0), Way::Hairpin(0.5, 1.0)];
const GULPS: &[Way] = &[Way::Slide(-250.0), Way::Staccato];
const RUNS_DOWN: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-900.0),
    Way::Hairpin(0.9, 0.05),
];
/// A plop in a pond; two notes that find each other; one that goes sour; a dying swan, and her sob.
const PLOP: &[Way] = &[Way::Fall(-700.0), Way::Staccato];
const FINDS: &[Way] = &[Way::Scoop(-120.0), Way::Hairpin(0.4, 1.0)];
const SOURS: &[Way] = &[Way::Slide(90.0), Way::Hairpin(0.8, 0.6)];
const DYING: &[Way] = &[Way::Vibrato(45.0), Way::Hairpin(0.7, 0.9)];
const SOBS: &[Way] = &[Way::Scoop(-200.0), Way::Slide(-300.0), Way::Hairpin(1.0, 0.3)];
const LAST_BREATH: &[Way] = &[
    Way::Tech(Technique::Tremolo),
    Way::Vibrato(70.0),
    Way::Hairpin(0.5, 0.8),
];
/// A limp.
const LIMPS: &[Way] = &[Way::Slide(-100.0), Way::Staccato];
/// A bag that has burst its band: a rude noise, a short one and a long one; a whirl that runs down; a creak of wood; a
/// stone that flies; cloth.
const PFFT: &[Way] = &[Way::Wobble(300.0, 5.0), Way::Hairpin(1.0, 0.6)];
const RUDE: &[Way] = &[Way::Reg(Register::Bass), Way::Wobble(120.0, 9.0), Way::Slide(-200.0)];
const WHISTLES_UP: &[Way] = &[Way::Slide(1200.0), Way::Hairpin(0.4, 1.0)];
const RUNS_SLOW: &[Way] = &[Way::Wobble(250.0, 3.5), Way::Slide(-900.0), Way::Hairpin(1.0, 0.3)];
const PANTS: &[Way] = &[Way::Reg(Register::Bass), Way::Slide(200.0), Way::Hairpin(0.2, 0.8)];
const RRRIP: &[Way] = &[Way::Wobble(200.0, 18.0), Way::Slide(-700.0)];
/// A paw, no more; a wooden knock; a tail of tin; a chord by the water; a swan that falls; a hoof; a beam; the sea.
const PAW: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Stop];
const CLACKS: &[Way] = &[Way::Tech(Technique::KeyClick), Way::Stop];
const TWANG: &[Way] = &[Way::Wobble(150.0, 14.0), Way::Hairpin(1.0, 0.1)];
const SINGS_ON: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Vibrato(25.0)];
const THUDS: &[Way] = &[Way::Tongue(Technique::Breath), Way::Fall(-300.0)];
const SCRAPED: &[Way] = &[Way::Reg(Register::Bass), Way::Wobble(80.0, 16.0), Way::Slide(-150.0)];
const CREAKED: &[Way] = &[Way::Slide(150.0), Way::Wobble(40.0, 14.0), Way::Hairpin(0.6, 0.6)];
const WATER_NEARER: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(0.2, 1.0)];
/// What the endings of the ordinary attack of the FLUTE share.
const FLUTE_WIND: &[N] = &[
    n(-3.5, 0.15, C(-1)).by(SLAP),
    n(-3.0, 0.5, S(0)).by(CHARMS),
    n(-2.5, 0.5, S(1)).by(CHARMS).slur(),
    n(-2.0, 0.5, S(2)).by(CHARMS).slur(),
    n(-1.5, 0.45, S(1)).by(CHARMS).slur(),
    n(-1.0, 0.45, C(2)).by(AIR).db(2.0),
];
/// What the endings of the ordinary attack of the PICCOLO share.
const PICCOLO_WIND: &[N] = &[
    n(-4.0, 0.9, C(1)).by(PROPELLER),
    n(-3.5, 0.2, C(1)).by(STAC),
    n(-3.0, 0.2, C(0)).by(STAC),
    n(-2.5, 0.4, C(-1)).by(BOING),
    n(-2.0, 0.95, C(0)).by(CLIMBS),
    n(-1.0, 0.45, T(0)).by(DIVES),
];
/// What the endings of the ordinary attack of the BASS CLARINET share.
const BASS_CLARINET_WIND: &[N] = &[
    n(-4.0, 0.2, L(2)).by(SLAP).hard(),
    n(-3.0, 0.1, T(0)).by(CLICK).db(5.0),
    n(-2.88, 0.1, T(1)).by(CLICK).db(3.0),
    n(-2.77, 0.1, T(2)).by(CLICK).db(2.0),
    n(-2.67, 0.1, T(3)).by(CLICK),
    n(-2.0, 0.1, S(-3)).by(STAC),
    n(-1.82, 0.1, S(-2)).by(STAC),
    n(-1.64, 0.1, S(-1)).by(STAC),
    n(-1.46, 0.1, S(0)).by(STAC),
    n(-1.28, 0.1, S(1)).by(STAC),
    n(-1.1, 0.1, S(2)).by(STAC),
    n(-0.92, 0.1, S(3)).by(STAC),
    n(-0.74, 0.1, S(4)).by(STAC),
];
/// A gull.
const GULL: &[Way] = &[Way::Slide(-500.0), Way::Tech(Technique::Growl), Way::Staccato];
/// What the endings of the ordinary attack of the CONTRABASS CLARINET share.
const CONTRABASS_CLARINET_WIND: &[N] = &[
    n(-4.0, 0.3, C(3)).by(STAC),
    n(-3.0, 0.3, C(4)).by(STAC),
    n(-2.0, 0.2, S(0)).by(TUFF).db(-4.0),
    n(-1.5, 0.2, S(1)).by(TUFF).db(-2.0),
    n(-1.0, 0.2, S(2)).by(TUFF),
    n(-0.72, 0.18, S(3)).by(TUFF).db(1.0),
];
/// Water that closes over something big; a periscope that comes up under you, and squeaks at the top.
const CLOSES: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-500.0),
    Way::Hairpin(1.0, 0.2),
];
const GLIDES_UP: &[Way] = &[Way::Slide(900.0), Way::Hairpin(0.4, 0.9)];
/// What the endings of the ordinary attack of the CONTRABASSOON share.
const CONTRABASSOON_WIND: &[N] = &[
    n(-3.5, 0.15, C(2)).by(CLICK).db(4.0),
    n(-3.3, 0.15, C(2)).by(CLICK).db(4.0),
    n(-3.0, 0.95, C(0)).by(FLUTTER),
    n(-2.0, 0.2, C(-1)).by(STOP).hard(),
    n(-1.5, 0.4, C(1)).by(RUST),
    n(-1.0, 0.3, C(2)).by(RUST),
    n(-0.65, 0.1, T(0)).by(STOP),
];

pub(super) const ROWS: [Row; 10] = [
    row(
        "FLUTE",
        [
            // Crystal cobra: a pipe is played, and it sways; it strikes, and breaks; only its false teeth hang on: clack, clack,
            // clack; and home they hop, clacking all the way
            own(
                &[
                    n(-3.5, 0.15, C(-1)).by(SLAP),
                    n(-3.0, 0.5, S(0)).by(CHARMS),
                    n(-2.5, 0.5, S(1)).by(CHARMS),
                    n(-2.0, 0.5, S(2)).by(CHARMS),
                    n(-1.5, 0.45, S(1)).by(CHARMS),
                    n(-1.0, 0.45, C(2)).by(AIR).db(2.0),
                ],
                &[&[
                    n(0.0, 0.12, T(2)).by(FLUTTER),
                    n(0.13, 0.1, T(0)).by(STOP),
                    n(0.23, 0.1, T(1)).by(STOP),
                    n(0.33, 0.1, T(3)).by(STOP),
                ]],
            )
            .act(&[
                n(0.5, 0.1, C(1)).by(SLAP),
                n(1.0, 0.1, C(1)).by(SLAP),
                n(1.5, 0.1, C(1)).by(SLAP),
                n(2.0, 0.1, C(2)).by(SLAP).db(-2.0),
                n(2.5, 0.1, C(1)).by(SLAP).db(-4.0),
                n(3.0, 0.1, C(2)).by(SLAP).db(-6.0),
                n(3.5, 0.1, C(1)).by(SLAP).db(-8.0),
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
            // SNAKE DANCE: two of them sway, tick, tick; they squeeze; and then it is a tango, with a rose between their teeth: a
            // step to that side, a long one to this; they whirl you round, faster; stop; and the rose comes down
            own(
                &[
                    n(-4.0, 0.45, S(0)).by(CHARMS),
                    n(-3.5, 0.45, S(1)).by(CHARMS),
                    n(-3.0, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.5, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.0, 1.4, S(2)).by(SAGS),
                ],
                &[
                    &[n(0.0, 0.45, C(0)).with(&[C(1)]).by(CREAKS)],
                    &[n(0.0, 0.45, C(1)).with(&[C(2)]).by(CREAKS)],
                ],
            )
            .act(&[
                n(1.0, 0.16, C(2)).by(STAC),
                n(1.5, 0.42, C(1)).by(ENDLESS),
                n(2.0, 0.38, S(2)).by(TRILL),
                n(2.39, 0.36, S(4)).by(TRILL),
                n(2.8, 0.1, C(2)).by(STOP).db(1.0),
                n(3.1, 0.6, T(0)).by(SOFT).db(-2.0),
            ])
            .alone(&[
                n(1.05, 0.1, T(0)).by(STOP),
                n(1.15, 0.1, T(1)).by(STOP),
                n(1.25, 0.1, T(2)).by(STOP),
                n(1.35, 0.1, T(3)).by(STOP),
                n(1.45, 0.1, T(4)).by(STOP),
                n(1.55, 0.1, T(5)).by(STOP),
                n(1.65, 0.25, T(6)).by(STOP),
            ]),
            // PICCOLO: a basket; the smallest snake there is, and how it hisses; and nothing; something rises behind it, as low as it
            // goes; and wears a crown: ting; it bites, and the small one hisses with it; it chews; gulp; and the crown is much too big:
            // clonk; and still it hisses
            own(
                &[
                    n(-4.0, 0.15, C(-1)).by(SLAP),
                    n(-3.0, 0.3, T(0)).by(PROUD_HISS).db(-3.0),
                    n(-1.5, 0.98, L(0)).by(HOOD),
                    n(-1.0, 0.14, T(2)).by(STOP),
                ],
                &[
                    &[
                        n(0.0, 0.16, L(0)).with(&[L(1)]).by(SLAP),
                        n(0.17, 0.25, T(0)).by(PROUD_HISS).db(-4.0),
                    ],
                    &[
                        n(0.0, 0.16, L(1)).with(&[L(2)]).by(SLAP),
                        n(0.17, 0.25, T(0)).by(PROUD_HISS).db(-4.0),
                    ],
                    &[
                        n(0.0, 0.16, L(0)).with(&[L(2)]).by(SLAP),
                        n(0.17, 0.25, T(0)).by(PROUD_HISS).db(-4.0),
                    ],
                    &[
                        n(0.0, 0.16, L(0)).with(&[L(1)]).by(SLAP),
                        n(0.17, 0.25, T(1)).by(PROUD_HISS).db(-4.0),
                    ],
                ],
            )
            .stays(&[
                n(2.05, 0.2, L(1)).by(CHEWS),
                n(2.3, 0.2, L(0)).by(CHEWS),
                n(2.55, 0.2, L(1)).by(CHEWS),
                n(2.85, 0.3, L(2)).by(GULPS),
                n(3.35, 0.14, C(-1)).by(SLAP),
                n(3.55, 0.35, T(0)).by(PROUD_HISS).db(-4.0),
            ])
            .band(&[(-2.6, -1.5, OUT)]),
        ],
    )
    .again(&[
        // the lid does not come: a rattle, a rattle; so the basket hops over as it is: hop, hop; tok, wicker; tup, there is the
        // lid, on your head; oh? a shrug
        own(
            &[
                n(-3.5, 0.14, C(2)).by(RATTLES),
                n(-3.0, 0.14, C(2)).by(RATTLES).db(2.0),
                n(-2.0, 0.15, C(-1)).by(SLAP).hard(),
                n(-1.0, 0.15, C(0)).by(SLAP).hard(),
            ],
            &[&[n(0.0, 0.2, C(-1)).with(&[C(0)]).by(SLAP)]],
        )
        .act(&[
            n(0.85, 0.12, C(1)).by(SLAP),
            n(1.0, 0.6, C(1)).by(ASKS),
            n(2.2, 0.5, C(2)).by(SHRUGS),
        ]),
        // it needs spectacles: glass; clink, they are on your nose now; blink; blink
        own(
            FLUTE_WIND,
            &[&[
                n(0.0, 0.12, T(2)).by(FLUTTER),
                n(0.13, 0.1, T(0)).by(STOP),
                n(0.23, 0.1, T(1)).by(STOP),
                n(0.33, 0.1, T(2)).by(STOP),
                n(0.43, 0.1, T(3)).by(STOP),
            ]],
        )
        .act(&[
            n(0.7, 0.15, T(1)).by(STOP),
            n(0.86, 0.15, T(2)).by(STOP).db(-3.0),
            n(1.5, 0.08, T(0)).by(STOP).db(-5.0),
            n(1.9, 0.08, T(0)).by(STOP).db(-5.0),
        ]),
    ]),
    row(
        "PICCOLO",
        [
            // Here comes the plane, by what is on the spoon. Mash: it hums round; no, no; boink, off the dummy; it climbs, and dives;
            // splat; the spoon clatters; and ta-da, a bib
            own(PICCOLO_WIND, &[&[n(0.0, 0.35, L(0)).by(SPLAT)]]).stays(&[
                n(0.85, 0.12, C(4)).by(STOP),
                n(1.0, 0.12, C(3)).by(STOP),
                n(1.2, 0.12, C(4)).by(STOP).db(-2.0),
                n(1.6, 0.17, C(2)).by(STAC),
                n(1.78, 0.35, C(3)).by(SOFT).slur(),
            ]),
            // SHAPE NOTES: a box slides over the table; squeak, squeak: a rubber hammer on its own head; it whirls; and squeak, tok:
            // not that hole; not that one; in; and nothing; boing; thump, out. If you are gone: click, click, click, it was so easy
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.83, 0.12, C(1)).by(CLICK).db(3.0),
                    n(-3.67, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.0, 0.25, C(0)).by(RUBBER),
                    n(-2.5, 0.25, C(0)).by(RUBBER),
                    n(-2.0, 0.95, C(0)).by(WHIRLS_UP),
                    n(-1.0, 0.45, C(2)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.14, S(4)).by(RUBBER), n(0.15, 0.12, C(-1)).by(STOP)],
                    &[n(0.0, 0.14, S(3)).by(RUBBER), n(0.15, 0.12, C(-1)).by(STOP)],
                    &[n(0.0, 0.14, S(2)).by(RUBBER), n(0.15, 0.4, L(0)).by(STOP)],
                ],
            )
            .act(&[n(2.9, 0.4, C(1)).by(BOING), n(3.5, 0.2, L(0)).by(STOP)])
            .alone(&[
                n(2.05, 0.12, C(1)).by(CLICK).db(2.0),
                n(2.5, 0.12, C(2)).by(CLICK).db(2.0),
                n(3.0, 0.12, C(3)).by(CLICK).db(2.0),
            ]),
            // QUICK CHANGE: a cloth; puff, puff, puff; it is folded, a corner, a corner, a corner; and pinned: ow!; it is not dry; and
            // a fly comes, and stays. If you are gone: flop, the cloth, and the fly all the same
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
                n(1.0, 0.7, L(0)).by(WOBBLES_DOWN),
                n(2.0, 0.9, T(1)).by(FLY).db(-4.0),
                n(3.0, 0.8, T(2)).by(FLY).db(-6.0),
            ])
            .alone(&[
                n(0.95, 0.2, C(-1)).by(FLAP),
                n(2.0, 0.9, T(1)).by(FLY).db(-4.0),
                n(3.0, 0.8, T(2)).by(FLY).db(-6.0),
            ]),
            // GLASS SHATTER: a glass for each of you, clink, clink, clink; plip, the dummy falls out, plip, plip, and everything stops;
            // a long breath in; and the scream; and a glass bursts for every blow; and nothing; plop, it is back in
            own(
                &[
                    n(-4.0, 0.45, C(2)).by(PING),
                    n(-3.5, 0.45, C(3)).by(PING),
                    n(-3.0, 0.45, C(4)).by(PING),
                    n(-2.5, 0.4, C(3)).by(PING).db(-1.0),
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
                n(2.5, 0.2, C(-1)).by(GLUG),
                n(2.75, 0.2, C(1)).by(STAC),
                n(3.0, 0.2, C(2)).by(STAC),
                n(3.25, 0.35, C(3)).by(STAC),
            ])
            .band(&[(-2.0, -0.5, OUT), (1.9, 2.5, -14.0)]),
        ],
    )
    .again(&[
        // a whole broccoli: bomp, crunch; it stands on your head on a spring; plop, a floret for your neighbour; it nods, and nods
        own(
            PICCOLO_WIND,
            &[&[n(0.0, 0.14, L(0)).by(STOP), n(0.16, 0.3, L(1)).by(RATTLES)]],
        )
        .stays(&[
            n(0.55, 0.4, C(0)).by(GROWS),
            n(1.0, 0.2, C(-1)).by(PLOP),
            n(2.0, 0.35, C(1)).by(BOING).db(-2.0),
            n(3.0, 0.35, C(1)).by(BOING).db(-4.0),
        ]),
        // noodles: clonk, the bowl is on your head; a meatball bounces off; the bowl is sucked away; clack; ta-da, what a haircut
        own(
            PICCOLO_WIND,
            &[&[
                n(0.0, 0.14, L(1)).with(&[L(0)]).by(STOP),
                n(0.16, 0.35, C(0)).by(QUIVERS),
            ]],
        )
        .stays(&[
            n(1.0, 0.2, C(-1)).by(PLOP),
            n(1.5, 0.45, C(1)).by(SLURP),
            n(2.5, 0.14, C(3)).by(STOP),
            n(2.65, 0.1, C(2)).by(STOP).db(-3.0),
            n(3.1, 0.17, C(2)).by(STAC),
            n(3.28, 0.35, C(3)).by(SOFT).slur(),
        ]),
    ]),
    row(
        "CLARINET",
        [
            // A cat on soft paws: from step to step to step; the claws, one, two, three; and it licks its paw, and licks it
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
                n(1.0, 0.3, C(0)).by(LICKS),
                n(1.5, 0.3, C(0)).by(LICKS).db(-1.0),
                n(2.0, 0.3, C(0)).by(LICKS).db(-2.0),
                n(2.5, 0.3, C(0)).by(LICKS).db(-3.0),
                n(3.0, 0.3, C(0)).by(LICKS).db(-4.0),
                n(3.5, 0.3, C(0)).by(LICKS).db(-5.0),
            ]),
            // SQUEAK: a tin mouse is wound up, click, click, click, click; it whirrs off, stops, looks; stops, looks; and SQUEAK, as high
            // as it goes; and it was only tin: boing; an ear, an ear; the tail; and it still plays its little tune; and breaks off in
            // the middle; its eyes fall out; and nothing but a tremble
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.75, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.5, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.25, 0.12, C(0)).by(CLICK).db(3.0),
                    n(-3.0, 0.85, C(2)).by(WHIRR).db(-3.0),
                    n(-2.0, 0.8, C(3)).by(WHIRR).db(-2.0),
                    n(-1.0, 0.45, C(4)).by(WHIRR),
                ],
                &[&[n(0.0, 0.45, T(0)).by(SQUEAK)]],
            )
            .act(&[
                n(0.65, 0.3, C(1)).by(BOING),
                n(0.95, 0.12, C(-1)).by(PLOP).db(-2.0),
                n(1.1, 0.12, C(-2)).by(PLOP).db(-2.0),
                n(1.3, 0.25, C(2)).by(TWANG).db(-2.0),
                n(1.6, 0.2, S(4)).by(STAC).db(-2.0),
                n(1.85, 0.2, S(5)).by(STAC).db(-2.0),
                n(2.1, 0.2, S(4)).by(STAC).db(-2.0),
                n(2.35, 0.2, S(2)).by(STAC).db(-2.0),
                n(2.6, 0.2, S(4)).by(STAC).db(-2.0),
                n(2.85, 0.12, S(7)).by(STOP).db(-2.0),
                n(3.1, 0.14, L(1)).by(STOP),
                n(3.3, 0.14, L(0)).by(STOP),
                n(3.5, 0.45, C(0)).by(TREMBLES).db(-6.0),
            ])
            .band(&[(1.5, 3.9, -9.0)]),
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
    )
    .again(&[
        // it walks up; hm; it puts a paw on you, no more; and pushes; and pushes; and pushes, looking at us; plonk, off the
        // table; nothing; it licks its paw; and hop, there you are again
        own(
            &[
                n(-3.0, 0.17, C(0)).by(SOFT).db(-3.0),
                n(-2.0, 0.17, C(1)).by(SOFT).db(-3.0),
                n(-1.0, 0.17, C(2)).by(SOFT).db(-3.0),
                n(-0.8, 0.3, C(3)).by(HOLDS).db(-2.0),
            ],
            &[&[n(0.0, 0.12, C(0)).by(PAW)]],
        )
        .act(&[
            n(0.5, 0.3, C(-1)).by(PUSHES).db(-2.0),
            n(1.0, 0.3, C(-1)).by(PUSHES).db(-1.0),
            n(1.5, 0.42, C(-1)).by(PUSHES),
            n(1.95, 0.2, L(0)).by(SLAP),
            n(2.6, 0.3, C(0)).by(LICKS).db(-3.0),
            n(2.95, 0.2, C(2)).by(STAC),
        ])
        .under(-5.0),
        // the third time it takes your place: it skids in on its belly; flop, it sits down on you; out you shoot, like soap; it
        // purrs, and does not stop for anybody; its tail brushes you off, tap; and tap; pff; and home, a hop
        own(
            &[
                n(-3.0, 0.95, C(0)).by(RHAPSODY),
                n(-2.0, 0.12, L(0)).by(STOP).hard(),
                n(-1.87, 0.6, C(2)).by(BELLY),
                n(-1.0, 0.1, C(0)).by(STAC),
                n(-0.88, 0.1, C(1)).by(STAC),
                n(-0.76, 0.1, C(0)).by(STAC),
                n(-0.64, 0.1, C(1)).by(STAC),
            ],
            &[&[
                n(0.0, 0.2, L(0)).with(&[C(-1)]).by(PLOP),
                n(0.22, 0.35, C(1)).by(TOO_HIGH),
            ]],
        )
        .act(&[
            n(1.0, 0.46, L(0)).by(FLUTTER).db(-4.0),
            n(1.5, 0.1, C(3)).by(STAC),
            n(1.64, 0.82, L(0)).by(FLUTTER).db(-4.0),
            n(2.5, 0.1, C(3)).by(STAC),
            n(2.64, 0.32, L(0)).by(FLUTTER).db(-4.0),
            n(3.0, 0.2, C(1)).by(AIR).db(-1.0),
            n(3.4, 0.12, C(2)).by(STAC).db(-3.0),
        ])
        .alone(&[
            n(0.5, 0.45, L(0)).by(FLUTTER).db(-4.0),
            n(2.05, 0.85, L(0)).by(FLUTTER).db(-5.0),
            n(3.0, 0.2, C(1)).by(AIR).db(-1.0),
        ]),
    ]),
    row(
        "BASS CLARINET",
        [
            // Moving in: plop, its cork pings off, tink, tink, tink; a run on eight feet; clack: it is in your shell; and it runs off
            // with you on its quick dry little feet; snip, snap, snip; and the same feet home
            own(BASS_CLARINET_WIND, &[&[n(0.0, 0.25, L(0)).with(&[C(2)]).by(SLAP)]])
                .act(&[
                    n(0.5, 0.1, S(0)).by(STAC),
                    n(0.66, 0.1, S(1)).by(STAC),
                    n(0.82, 0.1, S(2)).by(STAC),
                    n(0.98, 0.1, S(3)).by(STAC),
                    n(1.14, 0.1, S(2)).by(STAC),
                    n(1.3, 0.1, S(1)).by(STAC),
                    n(1.75, 0.14, C(1)).by(SLAP),
                    n(2.0, 0.14, C(2)).by(SLAP),
                    n(2.25, 0.14, C(0)).by(SLAP).db(-1.0),
                    n(2.5, 0.1, S(3)).by(STAC).db(-2.0),
                    n(2.66, 0.1, S(2)).by(STAC).db(-2.0),
                    n(2.82, 0.1, S(1)).by(STAC).db(-3.0),
                    n(2.98, 0.1, S(2)).by(STAC).db(-3.0),
                    n(3.14, 0.1, S(1)).by(STAC).db(-4.0),
                    n(3.3, 0.1, S(0)).by(STAC).db(-5.0),
                ])
                .alone(&[
                    n(0.5, 0.3, T(1)).by(SQUEAK),
                    n(0.9, 0.14, C(-1)).by(SLAP),
                    n(2.05, 0.1, S(3)).by(STAC).db(-2.0),
                    n(2.25, 0.1, S(2)).by(STAC).db(-2.0),
                    n(2.45, 0.1, S(3)).by(STAC).db(-3.0),
                    n(2.65, 0.1, S(2)).by(STAC).db(-4.0),
                    n(3.0, 0.2, L(2)).by(GLUG),
                ])
                .off(&[
                    n(0.0, 0.14, C(1)).with(&[L(0)]).by(SLAP),
                    n(0.4, 0.25, T(1)).by(SQUEAK),
                    n(0.8, 0.1, S(4)).by(STAC),
                    n(0.95, 0.1, S(3)).by(STAC),
                    n(1.1, 0.1, S(4)).by(STAC),
                    n(1.25, 0.1, S(3)).by(STAC),
                    n(1.5, 0.2, L(2)).by(GLUG),
                ]),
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
            // MULTIPHONICS: a ping; the water closes over something big; a ping and a torpedo, and another; and what was looking comes
            // up right under you, squeaks at the top, blinks, and takes you down with it again
            own(
                &[
                    n(-4.0, 0.9, C(3)).by(PING),
                    n(-3.0, 0.8, L(1)).by(CLOSES),
                    n(-2.0, 0.3, C(3)).by(PING),
                    n(-1.65, 0.6, L(0)).by(GROWS).db(-3.0),
                    n(-1.0, 0.3, C(4)).by(PING),
                ],
                &[
                    &[n(0.0, 0.8, C(2)).with(&[C(-1)]).by(FLUTTER)],
                    &[n(0.0, 0.9, C(1)).with(&[C(-2)]).by(FLUTTER)],
                ],
            )
            .act(&[
                n(2.1, 0.5, C(1)).by(GLIDES_UP),
                n(2.62, 0.12, T(1)).by(SQUEAK),
                n(2.8, 0.1, C(3)).by(CLICK).db(3.0),
                n(3.5, 0.3, C(2)).by(PULLED),
                n(3.82, 0.15, C(-1)).by(GLUG).db(-2.0),
            ])
            .alone(&[
                n(2.1, 0.5, C(1)).by(GLIDES_UP),
                n(2.8, 0.2, C(3)).by(ASKS).db(-1.0),
                n(3.5, 0.3, C(2)).by(PULLED),
            ]),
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
    )
    .again(&[
        // somebody lives there already: clack; knock, knock, from inside; pop, out it goes; the landlord's claw snaps after it,
        // and snaps, and snaps, while its feet get smaller and smaller
        own(
            BASS_CLARINET_WIND,
            &[&[
                n(0.0, 0.12, L(0)).with(&[C(2)]).by(SLAP),
                n(0.18, 0.1, C(0)).by(CLICK).db(5.0),
                n(0.32, 0.1, C(0)).by(CLICK).db(5.0),
            ]],
        )
        .act(&[
            n(0.5, 0.16, C(4)).by(SLAP).hard(),
            n(0.7, 0.08, T(0)).by(STAC).db(-4.0),
            n(0.84, 0.08, T(1)).by(STAC).db(-4.0),
            n(1.0, 0.14, C(1)).by(SLAP),
            n(1.2, 0.08, T(0)).by(STAC).db(-6.0),
            n(1.34, 0.08, T(1)).by(STAC).db(-6.0),
            n(1.5, 0.14, C(1)).by(SLAP).db(-1.0),
            n(1.7, 0.08, T(0)).by(STAC).db(-8.0),
            n(1.84, 0.08, T(1)).by(STAC).db(-8.0),
            n(2.0, 0.14, C(1)).by(SLAP).db(-2.0),
            n(2.25, 0.08, T(0)).by(STAC).db(-10.0),
            n(2.39, 0.08, T(1)).by(STAC).db(-10.0),
            n(3.0, 0.14, C(1)).by(SLAP).db(-4.0),
        ])
        .alone(&[
            n(0.5, 0.3, T(1)).by(SQUEAK),
            n(0.9, 0.14, C(-1)).by(SLAP),
            n(2.05, 0.1, S(3)).by(STAC).db(-2.0),
            n(2.25, 0.1, S(2)).by(STAC).db(-2.0),
            n(2.45, 0.1, S(3)).by(STAC).db(-3.0),
            n(2.65, 0.1, S(2)).by(STAC).db(-4.0),
            n(3.0, 0.2, L(2)).by(GLUG),
        ])
        .off(&[
            n(0.0, 0.14, C(1)).with(&[L(0)]).by(SLAP),
            n(0.4, 0.25, T(1)).by(SQUEAK),
            n(0.8, 0.1, S(4)).by(STAC),
            n(0.95, 0.1, S(3)).by(STAC),
            n(1.1, 0.1, S(4)).by(STAC),
            n(1.25, 0.1, S(3)).by(STAC),
            n(1.5, 0.2, L(2)).by(GLUG),
        ]),
        // it likes it there: clack; thud, a roof; plop, a chimney; a flowerpot; and a sunflower grows, higher, and higher
        own(BASS_CLARINET_WIND, &[&[n(0.0, 0.25, L(0)).with(&[C(2)]).by(SLAP)]])
            .act(&[
                n(0.5, 0.2, L(0)).by(SLAP),
                n(0.9, 0.16, C(0)).by(GLUG),
                n(1.36, 0.1, C(3)).by(CLICK).db(5.0),
                n(1.55, 0.4, C(0)).by(SOFT),
                n(2.0, 0.45, C(1)).by(SOFT),
                n(2.5, 1.0, C(2)).by(SOFT),
            ])
            .alone(&[
                n(0.5, 0.3, T(1)).by(SQUEAK),
                n(0.9, 0.14, C(-1)).by(SLAP),
                n(2.05, 0.1, S(3)).by(STAC).db(-2.0),
                n(2.25, 0.1, S(2)).by(STAC).db(-2.0),
                n(2.45, 0.1, S(3)).by(STAC).db(-3.0),
                n(2.65, 0.1, S(2)).by(STAC).db(-4.0),
                n(3.0, 0.2, L(2)).by(GLUG),
            ])
            .off(&[
                n(0.0, 0.14, C(1)).with(&[L(0)]).by(SLAP),
                n(0.4, 0.25, T(1)).by(SQUEAK),
                n(0.8, 0.1, S(4)).by(STAC),
                n(0.95, 0.1, S(3)).by(STAC),
                n(1.1, 0.1, S(4)).by(STAC),
                n(1.25, 0.1, S(3)).by(STAC),
                n(1.5, 0.2, L(2)).by(GLUG),
            ]),
    ]),
    row(
        "OBOE",
        [
            // Tuning A, a fondue: a fork is struck: ting: that is the A; the pot slides in, and slops; SPLOTCH; you are stirred; and pulled
            // out, higher, higher, on a string of cheese; and splotch; and the fork hums on, empty
            own(
                &[
                    n(-3.5, 0.12, C(3)).by(CLICK).db(3.0),
                    n(-3.35, 1.7, C(0)).by(PING),
                    n(-1.5, 0.55, C(0)).by(CREAKS).db(-2.0),
                    n(-0.9, 0.35, C(1)).by(GLUG).db(-3.0),
                ],
                &[&[n(0.0, 0.3, L(0)).with(&[C(0)]).by(SPLAT), n(0.4, 0.5, L(0)).by(GROWS)]],
            )
            .act(&[
                n(1.0, 0.45, C(0)).by(RISES),
                n(1.5, 0.45, C(1)).by(RISES),
                n(2.0, 0.4, C(2)).by(RISES),
                n(2.45, 0.25, L(0)).with(&[C(1)]).by(SPLAT),
                n(2.72, 0.9, C(0)).by(SHRUGS).db(-2.0),
            ])
            .alone(&[n(0.5, 0.9, C(3)).by(PING)]),
            // DOUBLE REED: a line to cut along; hop, hop, snip, snip; and it is cut in two; and then a haircut: snip snip snip snip;
            // a cape is shaken out; and two more in the air, to finish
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
                        n(0.2, 0.28, C(0)).with(&[C(-1)]),
                    ],
                ],
            )
            .stays(&[
                n(1.5, 0.07, C(2)).with(&[C(1)]).by(STOP),
                n(1.67, 0.07, C(3)).with(&[C(2)]).by(STOP),
                n(1.83, 0.07, C(2)).with(&[C(1)]).by(STOP),
                n(2.0, 0.07, C(3)).with(&[C(2)]).by(STOP),
                n(2.14, 0.11, C(1)).by(AIR).db(-2.0),
                n(2.32, 0.14, C(2)).by(AIR).db(-2.0),
                n(2.6, 0.1, C(2)).with(&[C(1)]).by(STOP).db(-2.0),
                n(2.9, 0.1, C(3)).with(&[C(2)]).by(STOP).db(-4.0),
            ]),
            // ENDLESS NOTE: gulp, gulp, gulp, it breathes in; and then one note, and it does not stop, whoever its thread goes through,
            // with the motor under it a fifth higher every time; whistling, it goes; smack; and it breaks, wheezes, and runs down
            own(
                &[
                    n(-4.0, 0.3, C(-1)).by(GULPS),
                    n(-3.5, 0.3, C(-1)).by(GULPS),
                    n(-3.0, 0.3, C(-1)).by(GULPS),
                    n(-2.5, 2.5, C(1)).by(COMES),
                ],
                &[
                    &[n(0.0, 0.98, C(1)).with(&[L(0)]).by(ENDLESS).slur()],
                    &[n(0.0, 0.98, C(1)).with(&[L(2)]).by(ENDLESS).slur()],
                    &[n(0.0, 0.98, C(1)).with(&[L(3)]).by(ENDLESS).slur()],
                    &[
                        n(0.0, 0.4, C(1)).with(&[L(4)]).by(ENDLESS).slur(),
                        n(0.42, 0.12, C(-1)).by(STOP),
                        n(0.56, 0.35, C(1)).by(RUNS_DOWN),
                    ],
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
    )
    .again(&[
        // ... pancakes: a flat slap; up, a slide whistle; a plate is set down; flop; plip, the butter; the syrup, glug, glug; pomf, and
        // you are round again; clack
        own(
            &[
                n(-3.5, 0.12, C(3)).by(CLICK).db(3.0),
                n(-3.35, 1.7, C(0)).by(PING),
                n(-1.5, 0.95, C(0)).by(QUIVERS),
            ],
            &[&[
                n(0.0, 0.14, L(0)).with(&[C(0)]).by(CLACKS),
                n(0.3, 0.5, C(1)).by(TOO_HIGH),
            ]],
        )
        .act(&[
            n(0.9, 0.08, C(3)).by(CLICK).db(4.0),
            n(1.1, 0.2, L(0)).by(GLUG),
            n(1.5, 0.1, T(1)).by(STOP),
            n(1.7, 0.3, C(0)).by(GLUG).db(-3.0),
            n(2.05, 0.3, L(0)).by(GLUG).db(-3.0),
            n(2.45, 0.2, L(0)).with(&[C(0)]).by(STAC).db(1.0),
            n(2.8, 0.1, C(3)).by(CLICK).db(3.0),
        ])
        .alone(&[n(0.5, 0.9, C(3)).by(PING)]),
        // ... clack, and you are clamped in it: flat, sharp, flat; and there you have it, ting; and it lets you go, boing
        own(
            &[
                n(-3.5, 0.12, C(3)).by(CLICK).db(3.0),
                n(-3.35, 1.7, C(0)).by(PING),
                n(-1.5, 0.95, C(0)).by(QUIVERS),
            ],
            &[&[n(0.0, 0.14, C(0)).by(CLACKS), n(0.15, 0.3, C(0)).by(QUIVERS)]],
        )
        .act(&[
            n(0.5, 0.3, C(0)).by(FLAT_EEK),
            n(1.0, 0.3, C(1)).by(SHARP_EEK),
            n(1.5, 0.1, C(2)).by(SQUEAK),
            n(1.62, 0.8, C(3)).by(PING),
            n(2.5, 0.6, C(0)).by(BOING).db(-2.0),
        ])
        .alone(&[n(0.5, 0.9, C(3)).by(PING)]),
    ]),
    row(
        "ENGLISH HORN",
        [
            // The swan: she glides up, so calm, so long; and slaps you with both wings, broad; and then pecks, and pecks
            own(
                &[
                    n(-4.0, 1.95, C(0)).by(SOFT),
                    n(-2.0, 1.45, C(1)).by(GLIDES).slur(),
                    n(-1.0, 0.45, C(2)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.6, C(2)).with(&[C(0)]).by(GLIDES)]],
            )
            .act(&[n(1.5, 0.12, C(2)).by(STOP), n(2.0, 0.12, C(2)).by(STOP)]),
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
            // STILL WATER: plop; plop; plop, a stone, each time lower; a splash; two swans rise out of it, and two notes find each other:
            // a heart; tick, a kiss; oh?; she draws back, and trembles, and goes sour; slap
            own(
                &[
                    n(-3.0, 0.3, C(2)).by(PLOP),
                    n(-2.0, 0.3, C(1)).by(PLOP),
                    n(-1.0, 0.3, C(0)).by(PLOP),
                ],
                &[&[n(0.0, 0.35, C(-1)).by(SPLAT)]],
            )
            .act(&[
                n(0.9, 0.6, C(0)).by(GLIDES_UP).db(-3.0),
                n(1.6, 0.7, C(1)).with(&[C(0)]).by(FINDS).db(-2.0),
                n(2.35, 0.1, T(1)).by(STOP),
                n(2.5, 0.35, C(2)).by(ASKS).db(-2.0),
                n(2.95, 0.95, H(5)).with(&[C(0)]).by(SOURS).db(-2.0),
            ])
            .alone(&[
                n(1.0, 0.12, T(1)).by(STOP).db(-3.0),
                n(2.05, 0.4, C(1)).by(ASKS).db(-2.0),
                n(2.5, 1.0, C(0)).by(SOFT),
            ])
            .off(&[n(0.0, 0.14, C(0)).with(&[C(2)]).by(CLACKS)])
            .band(&[(0.9, 3.4, -9.0)]),
            // SWAN SONG: a slow, sad tune; a sob; a sob; a last high trembling note; it breaks off; flop, soft and heavy; flop, her
            // neck; nothing; one lonely tap on a glass; somebody throws roses; and she bows, and bows, very content
            own(
                &[
                    n(-4.0, 0.95, S(4)).by(DYING),
                    n(-3.0, 0.3, S(5)).by(SOBS),
                    n(-2.7, 0.65, S(3)).by(DYING),
                    n(-2.0, 0.3, S(4)).by(SOBS),
                    n(-1.7, 0.65, S(1)).by(DYING),
                    n(-1.0, 0.48, T(1)).by(LAST_BREATH),
                ],
                &[&[n(0.0, 0.3, L(0)).with(&[L(1)]).by(THUDS)]],
            )
            .act(&[
                n(0.5, 0.2, L(1)).by(GLUG).db(-4.0),
                n(2.0, 0.1, T(1)).by(CLICK).db(5.0),
                n(2.5, 0.1, C(2)).by(STAC).db(-3.0),
                n(2.62, 0.1, C(1)).by(STAC).db(-3.0),
                n(2.74, 0.1, C(3)).by(STAC).db(-4.0),
                n(3.0, 0.3, C(1)).by(SAGS),
                n(3.5, 0.3, C(0)).by(SAGS),
            ])
            .alone(&[
                n(2.05, 0.3, C(1)).by(ASKS),
                n(2.5, 0.4, C(1)).by(SAGS),
                n(3.0, 0.4, C(0)).by(SAGS),
            ])
            .band(&[(-4.0, -0.5, -10.0), (0.7, 1.95, -14.0)]),
        ],
    )
    .again(&[
        // ... a baby swan, as big as a house: four heavy steps, and it jumps; flomp, and you are its rubber ball; cheep?; and it
        // drops into the pond: a huge splash
        own(
            &[
                n(-2.5, 0.3, L(0)).by(THUDS),
                n(-2.0, 0.3, L(0)).by(THUDS),
                n(-1.5, 0.3, L(0)).by(THUDS).db(1.0),
                n(-1.0, 0.3, L(0)).by(THUDS).db(2.0),
                n(-0.6, 0.5, C(0)).by(GLIDES_UP).db(-2.0),
            ],
            &[&[
                n(0.0, 0.14, L(0)).with(&[C(0)]).by(THUDS),
                n(0.15, 0.3, C(1)).by(RUBBER),
            ]],
        )
        .act(&[
            n(1.3, 0.15, C(4)).by(ASKS),
            n(3.0, 0.15, L(0)).by(SPLAT).db(2.0),
            n(3.16, 0.75, C(1)).by(SPLASHES),
        ])
        .alone(&[
            n(2.05, 0.15, C(4)).by(ASKS),
            n(3.0, 0.15, L(0)).by(SPLAT).db(2.0),
            n(3.16, 0.75, C(1)).by(SPLASHES),
        ]),
        // ... bottoms up: she tips over, plop, and three bubbles; and slaps you with her wet foot; again; comes up; drips; and has
        // never been anything but a lady
        own(
            &[
                n(-4.0, 1.95, C(0)).by(SOFT),
                n(-2.0, 0.7, C(1)).by(GLIDES).slur(),
                n(-1.25, 0.25, C(-1)).by(PLOP).db(3.0),
                n(-0.95, 0.12, C(1)).by(PLOP).db(-2.0),
                n(-0.75, 0.12, C(2)).by(PLOP).db(-3.0),
                n(-0.56, 0.12, C(1)).by(PLOP).db(-5.0),
            ],
            &[&[n(0.0, 0.15, T(2)).with(&[C(0)]).by(FLAP).hard()]],
        )
        .act(&[
            n(1.5, 0.15, T(1)).with(&[C(0)]).by(FLAP).db(-2.0),
            n(2.15, 0.35, C(0)).by(GLIDES_UP).db(-2.0),
            n(2.55, 0.08, T(3)).by(STOP).db(-6.0),
            n(2.75, 0.08, T(4)).by(STOP).db(-7.0),
            n(2.95, 0.9, C(1)).by(SINGS_ON).db(-3.0),
        ])
        .alone(&[
            n(2.15, 0.35, C(0)).by(GLIDES_UP).db(-2.0),
            n(2.55, 0.08, T(3)).by(STOP).db(-6.0),
            n(2.75, 0.08, T(4)).by(STOP).db(-7.0),
            n(2.95, 0.9, C(1)).by(SINGS_ON).db(-3.0),
        ]),
    ]),
    row(
        "BASSOON",
        [
            // Tiptoe: quick little steps where nobody expects them; and a kick, and a cheeky hop; and down you come: thud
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
                    n(0.45, 0.12, C(2)).by(STOP),
                    n(0.6, 0.16, C(3)).by(STAC),
                ]],
            )
            .act(&[n(0.88, 0.25, L(0)).by(STAC)]),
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
            // MOUNTAIN KING: he creeps up, and there is a troll more, and a troll more, and they get faster; the tune goes on on your
            // heads; they stop, in the middle of it; something is behind them; run; and the King puts his foot down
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
                    &[n(0.0, 0.15, S(7)).by(STOP)],
                    &[n(0.0, 0.6, L(0)).with(&[L(2)]).by(GROWL)],
                ],
            )
            .stays(&[
                n(2.7, 0.1, S(8)).by(STOP).db(-3.0),
                n(2.8, 0.1, S(9)).by(STOP).db(-3.0),
                n(3.1, 0.3, L(0)).by(HOOD).db(-3.0),
            ]),
        ],
    )
    .again(&[
        // two of them, tied at the leg, in thirds, and not quite together; a kick; and over they go, one after the other; and limp
        // home
        own(
            &[
                n(-3.5, 0.12, C(1)).by(STOP),
                n(-3.42, 0.12, C(2)).by(STOP),
                n(-3.2, 0.2, C(0)).with(&[C(1)]).by(STAC),
                n(-2.5, 0.12, C(2)).by(STOP),
                n(-2.42, 0.12, C(3)).by(STOP),
                n(-2.2, 0.2, C(1)).with(&[C(2)]).by(STAC),
                n(-1.5, 0.12, C(3)).by(STOP),
                n(-1.42, 0.12, C(4)).by(STOP),
                n(-1.2, 0.2, C(2)).with(&[C(3)]).by(STAC),
            ],
            &[&[
                n(0.0, 0.25, C(-1)).with(&[C(0)]).by(STAC),
                n(0.5, 0.2, C(2)).by(FALLS),
                n(0.72, 0.25, C(0)).by(FALLS),
            ]],
        )
        .stays(&[
            n(1.6, 0.25, C(0)).by(LIMPS),
            n(1.95, 0.12, C(1)).by(STAC),
            n(2.25, 0.25, C(0)).by(LIMPS).db(-1.0),
            n(2.6, 0.12, C(1)).by(STAC).db(-1.0),
            n(2.9, 0.25, C(0)).by(LIMPS).db(-3.0),
            n(3.25, 0.12, C(1)).by(STAC).db(-3.0),
        ])
        .alone(&[
            n(2.05, 0.25, C(0)).by(LIMPS),
            n(2.4, 0.12, C(1)).by(STAC),
            n(2.7, 0.25, C(0)).by(LIMPS).db(-1.0),
            n(3.05, 0.12, C(1)).by(STAC).db(-1.0),
        ]),
        // a dash on tiptoe, and one; and down with a rake: clatter, wood; WHACK, you have stepped on it; clack, it falls back; a proud
        // little march; and WHACK: it has stepped on it, too, lower, and sillier; up it goes, and down; and thud, on its head
        own(
            &[
                n(-3.5, 0.09, C(1)).by(STOP),
                n(-3.37, 0.09, C(2)).by(STOP),
                n(-3.24, 0.09, C(1)).by(STOP),
                n(-2.5, 0.09, C(2)).by(STOP),
                n(-2.37, 0.09, C(3)).by(STOP),
                n(-2.24, 0.09, C(2)).by(STOP),
                n(-1.5, 0.12, C(3)).by(STOP).db(-3.0),
                n(-1.0, 0.1, C(2)).by(CLICK).db(4.0),
                n(-0.88, 0.1, C(0)).by(CLICK).db(4.0),
            ],
            &[&[n(0.0, 0.2, C(-1)).with(&[L(0), C(3)]).by(STOP)]],
        )
        .stays(&[
            n(0.52, 0.1, C(1)).by(STAC).db(-2.0),
            n(0.7, 0.1, C(0)).by(CLICK).db(5.0),
            n(0.85, 0.1, C(1)).by(STAC).db(-2.0),
            n(1.02, 0.1, C(2)).by(STAC).db(-2.0),
            n(1.2, 0.15, C(3)).by(STAC).db(-1.0),
            n(1.5, 0.22, L(0)).with(&[C(-1)]).by(QUACK).hard(),
            n(1.75, 0.22, C(1)).by(RISES).db(-3.0),
            n(2.0, 0.22, C(3)).by(FALLS).slur(),
            n(2.25, 0.2, L(0)).by(STAC),
        ]),
    ]),
    row(
        "CONTRABASSOON",
        [
            // Lefty loosey: tick, tick on the pipe; a gurgle; stuck: it is turned, and turned, tink; POP, and up it goes on a column of
            // water; glug; squeak, a rubber duck, on your head; quack
            own(
                CONTRABASSOON_WIND,
                &[&[n(0.0, 0.12, L(0)).by(STOP), n(0.14, 1.2, L(0)).by(COLUMN)]],
            )
            .stays(&[
                n(1.5, 0.3, C(-1)).by(GLUG),
                n(2.0, 0.2, C(4)).by(RUBBER).db(-1.0),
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
            // THERE'S YOUR PROBLEM: three heavy boots; tick; a putt, and you rattle through a glass pipe, down, and up; stuck; a rubber
            // duck looks out of the end: squeak?; and BANG, there you are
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
                        n(0.2, 0.38, C(3)).by(RUNS_DOWN).db(-2.0),
                        n(0.6, 0.38, C(1)).by(CLIMBS).db(-2.0),
                    ],
                    &[
                        n(0.0, 0.15, L(3)).by(STOP),
                        n(0.16, 0.4, C(3)).by(RUNS_DOWN).db(-2.0),
                        n(0.6, 0.38, C(1)).by(CLIMBS).db(-2.0),
                    ],
                ],
            )
            .act(&[
                n(1.2, 0.12, T(0)).by(STOP),
                n(1.5, 0.2, C(4)).by(RUBBER),
                n(2.0, 0.15, L(0)).with(&[C(0)]).by(SPLAT).db(3.0),
                n(2.16, 0.9, L(0)).by(COLUMN),
            ]),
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
    )
    .again(&[
        // ... an alligator lives in there: an iron lid rattles, and rattles, and flies off; CHOMP; it chews you, and chews; spits you
        // out; the duck squeaks; and the lid clanks shut. With you gone it gulps
        own(
            &[
                n(-3.5, 0.15, C(2)).by(CLICK).db(4.0),
                n(-3.3, 0.15, C(2)).by(CLICK).db(4.0),
                n(-3.0, 0.95, C(0)).by(FLUTTER),
                n(-2.0, 0.2, C(-1)).by(STOP),
                n(-1.5, 0.3, L(1)).by(RATTLES),
                n(-1.0, 0.38, L(2)).by(RATTLES).db(2.0),
                n(-0.55, 0.14, T(0)).by(PING).db(2.0),
            ],
            &[&[n(0.0, 0.16, C(0)).with(&[L(0)]).by(CHEWS)]],
        )
        .act(&[
            n(0.5, 0.2, C(-1)).by(CHEWS),
            n(1.0, 0.2, C(0)).by(CHEWS).db(-1.0),
            n(1.5, 0.2, C(1)).by(TCHOO),
            n(1.9, 0.2, C(4)).by(RUBBER).db(-1.0),
            n(3.0, 0.5, T(0)).by(PING).db(1.0),
        ])
        .alone(&[
            n(0.5, 0.2, C(-1)).by(CHEWS),
            n(2.05, 0.3, C(-1)).by(GULPS),
            n(2.5, 0.2, C(4)).by(RUBBER).db(-1.0),
            n(3.0, 0.5, T(0)).by(PING).db(1.0),
        ]),
        // ... you are the nut on a helicopter: it whirrs, higher and higher, and off; and comes down again, thud; and the nut rings
        // round your neck
        own(
            CONTRABASSOON_WIND,
            &[&[n(0.0, 0.1, L(0)).with(&[C(1)]).by(STOP), n(0.12, 1.15, L(1)).by(CLIMBS)]],
        )
        .stays(&[
            n(1.85, 0.14, L(0)).by(THUDS).db(1.0),
            n(2.0, 0.6, T(0)).by(PING),
            n(3.0, 0.2, C(3)).by(QUACK).db(-3.0),
        ]),
    ]),
    row(
        "CONTRABASS CLARINET",
        [
            // washing day: four pegs are pulled, a tuning run up to where each hangs, and the line goes slack: slap, and it rattles
            // down; it lands in the puddle, slurps itself up again and gives itself a shake
            own(
                CONTRABASS_CLARINET_WIND,
                &[
                    &[n(0.0, 0.15, L(0)).by(SLAP), n(0.16, 0.3, L(0)).by(FLUTTER)],
                    &[n(0.0, 0.3, C(0)).by(SLAP)],
                ],
            )
            .stays(&[
                n(0.5, 0.3, L(1)).by(SPLASHES),
                n(1.0, 0.95, C(0)).by(SLURP).db(-1.0),
                n(2.0, 0.12, C(3)).by(SLAP).hard(),
                n(2.18, 0.2, L(1)).by(SLAP).db(-1.0),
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
            // BIGGER BOAT: heave; heave; heave; and the rope trembles, and there is water, nearer and nearer; the ship: a wall, with
            // iron in it; peep, says the tug; and the ship answers
            own(
                &[
                    n(-4.0, 0.9, L(0)).by(HAULS).db(-5.0),
                    n(-3.0, 0.9, L(1)).by(HAULS).db(-2.0),
                    n(-2.0, 0.9, L(2)).by(HAULS).db(1.0),
                    n(-1.0, 0.48, C(0)).by(WATER_NEARER).db(2.0),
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
    )
    .again(&[
        // ... a shark: one low note follows the tug, and swells with every stroke of it; bomp; CHOMP; it chews you, clink, hard glass,
        // clink; CRACK, there go all its teeth, and patter over the page; and it is gone, backwards, with a splash
        own(
            &[
                n(-4.0, 0.95, C(0)).by(COMES).db(-6.0),
                n(-3.0, 0.9, C(0)).by(COMES).db(-4.0),
                n(-2.0, 0.2, S(0)).by(TUFF).db(-4.0),
                n(-1.76, 0.22, C(0)).by(COMES).db(-3.0),
                n(-1.5, 0.2, S(1)).by(TUFF).db(-2.0),
                n(-1.26, 0.22, C(0)).by(COMES).db(-2.0),
                n(-1.0, 0.2, S(2)).by(TUFF),
                n(-0.72, 0.18, S(3)).by(TUFF).db(1.0),
            ],
            &[
                &[n(0.0, 0.15, L(0)).by(SLAP), n(0.16, 0.3, L(0)).by(FLUTTER)],
                &[n(0.0, 0.3, C(0)).by(SLAP)],
            ],
        )
        .stays(&[
            n(0.5, 0.2, L(2)).with(&[L(0)]).by(CHEWS).db(1.0),
            n(1.0, 0.14, T(0)).with(&[C(0)]).by(STOP),
            n(1.5, 0.14, T(1)).with(&[C(0)]).by(STOP),
            n(2.0, 0.12, C(3)).with(&[L(0)]).by(SLAP).hard(),
            n(2.15, 0.07, C(4)).by(SLAP).db(-5.0),
            n(2.27, 0.07, C(3)).by(SLAP).db(-6.0),
            n(2.4, 0.4, C(1)).by(SPLASHES).db(-1.0),
            n(2.85, 0.07, C(4)).by(SLAP).db(-9.0),
        ]),
        // this line is made fast to the quay: an iron clank, two gulls, and something flops
        own(
            CONTRABASS_CLARINET_WIND,
            &[
                &[n(0.0, 0.15, L(0)).by(SLAP), n(0.16, 0.3, L(0)).by(FLUTTER)],
                &[n(0.0, 0.3, C(0)).by(SLAP)],
            ],
        )
        .stays(&[
            n(0.5, 0.3, L(0)).with(&[L(1)]).by(IRON).hard(),
            n(2.2, 0.15, T(0)).by(GULL).db(-3.0),
            n(2.5, 0.15, T(0)).by(GULL).db(-4.0),
            n(2.75, 0.15, L(0)).by(FLAP),
        ]),
    ]),
    row(
        "BAGPIPES",
        [
            // Bag inflate, golf: blown up, blown up, blown up, and let go; it lands on its end, a rattle of clubs; two small swishes; TOCK;
            // up you go, and down, a whistle; and round and round in the cup; plop
            own(
                &[
                    n(-4.0, 0.4, C(0)).by(DRONES),
                    n(-3.5, 0.4, S(1)).by(DRONES),
                    n(-3.0, 0.4, S(2)).by(DRONES),
                    n(-2.5, 0.85, C(1)).by(PFFT),
                    n(-1.5, 0.15, C(0)).with(&[L(0)]).by(STOP),
                    n(-1.33, 0.07, C(2)).by(STOP).db(-4.0),
                    n(-1.24, 0.07, C(3)).by(STOP).db(-5.0),
                    n(-0.93, 0.14, C(2)).by(PANTS).db(-6.0),
                    n(-0.7, 0.14, C(2)).by(PANTS).db(-6.0),
                ],
                &[&[
                    n(0.0, 0.1, C(3)).with(&[C(0)]).by(STOP),
                    n(0.14, 0.55, C(2)).by(WHISTLES_UP),
                    n(0.7, 0.55, C(4)).by(FALLS),
                ]],
            )
            .act(&[
                n(1.35, 0.06, C(3)).by(STOP),
                n(1.42, 0.06, C(2)).by(STOP),
                n(1.49, 0.06, C(3)).by(STOP),
                n(1.56, 0.06, C(2)).by(STOP),
                n(2.3, 0.16, C(0)).by(STAC),
            ]),
            // WAR CRY: a bray; it scrapes, and scrapes; and gallops, nearer; BONK, wood on wood; you whirl, slower, and lower; squeak!;
            // plop, your bonnet; and it trots off, quite content, a step of a jig, a step of a jig
            own(
                &[
                    n(-4.0, 0.3, C(3)).by(SQUEAK),
                    n(-3.5, 0.3, L(0)).by(SCRAPED),
                    n(-3.0, 0.3, L(0)).by(SCRAPED),
                    n(-2.5, 0.2, C(0)).by(DRONES),
                    n(-2.25, 0.1, C(0)).by(STOP),
                    n(-2.0, 0.2, S(1)).by(DRONES),
                    n(-1.75, 0.1, S(1)).by(STOP),
                    n(-1.5, 0.2, S(2)).by(DRONES),
                    n(-1.25, 0.1, S(2)).by(STOP),
                    n(-1.0, 0.2, C(2)).by(DRONES),
                    n(-0.75, 0.1, C(2)).by(STOP),
                ],
                &[&[n(0.0, 0.14, C(0)).with(&[L(0), C(1)]).by(STOP)]],
            )
            .act(&[
                n(0.5, 0.98, C(2)).by(RUNS_SLOW),
                n(1.5, 0.2, C(4)).by(SQUEAK),
                n(2.0, 0.15, C(0)).by(STOP),
                n(2.25, 0.1, C(1)).by(STOP).db(-2.0),
                n(2.4, 0.1, C(0)).by(STOP).db(-2.0),
                n(2.5, 0.2, C(2)).by(STAC),
                n(2.75, 0.1, C(1)).by(STOP).db(-3.0),
                n(2.9, 0.1, C(0)).by(STOP).db(-3.0),
                n(3.0, 0.2, C(3)).by(STAC),
                n(3.25, 0.1, C(1)).by(STOP).db(-6.0),
                n(3.4, 0.1, C(0)).by(STOP).db(-7.0),
            ])
            .alone(&[
                n(0.5, 0.45, C(2)).by(RUNS_SLOW),
                n(2.0, 0.15, C(0)).by(STOP),
                n(2.25, 0.1, C(1)).by(STOP).db(-2.0),
                n(2.4, 0.1, C(0)).by(STOP).db(-2.0),
                n(2.75, 0.1, C(1)).by(STOP).db(-3.0),
                n(2.9, 0.1, C(0)).by(STOP).db(-3.0),
                n(3.25, 0.1, C(1)).by(STOP).db(-6.0),
                n(3.4, 0.1, C(0)).by(STOP).db(-7.0),
            ]),
            // HIGHLAND FLING: a kick; hnn, and up it goes, a whole tree, and turns over; tock, tiny; and nothing; peep?; KRR-DONK, on its
            // end, on you; it creaks; a boulder drops on the other end: BOOM, and up you go; and down: DONK; and the stone goes home
            own(
                &[
                    n(-4.0, 0.15, C(0)).by(STOP).db(-3.0),
                    n(-3.5, 0.15, C(0)).by(STOP).hard(),
                    n(-2.5, 0.2, L(0)).by(SCRAPED),
                    n(-2.28, 0.75, C(1)).by(WHISTLES_UP),
                    n(-1.5, 0.2, C(4)).by(FALLS).slur(),
                    n(-1.25, 0.1, C(4)).by(STOP).db(-4.0),
                    n(-0.75, 0.2, C(3)).by(SQUEAK).db(-4.0),
                ],
                &[
                    &[n(0.0, 0.14, C(1)).by(RRRIP), n(0.15, 0.3, C(0)).with(&[L(0)]).by(STOP)],
                    &[
                        n(0.0, 0.2, L(0)).with(&[C(0)]).by(DRONES),
                        n(0.22, 0.8, C(0)).by(WHISTLES_UP),
                    ],
                ],
            )
            .act(&[
                n(0.5, 0.35, C(0)).by(CREAKED),
                n(2.5, 0.14, C(0)).with(&[L(0)]).by(STOP),
                n(2.75, 0.8, C(1)).by(WHISTLES_UP),
            ])
            .alone(&[n(2.05, 0.35, C(0)).by(CREAKED), n(2.6, 0.35, C(0)).by(SAGS)])
            .band(&[(-1.1, -0.5, OUT)]),
            // BAG BURST: the drones, a step higher with every breath; dead still; RRRIP, and for every one of you RRRIP; and a rag is
            // left, sinking
            own(
                &[
                    n(-4.0, 0.95, S(0)).by(DRONES),
                    n(-3.0, 0.95, S(1)).by(DRONES).db(1.0),
                    n(-2.0, 0.95, S(2)).by(DRONES).db(2.0),
                    n(-1.0, 0.48, S(3)).by(DRONES).db(3.0),
                ],
                &[
                    &[
                        n(0.0, 0.3, C(3)).with(&[C(1)]).by(RRRIP),
                        n(0.32, 0.6, C(2)).by(DEFLATES),
                    ],
                    &[n(0.0, 0.4, C(2)).by(RRRIP)],
                    &[n(0.0, 0.4, C(1)).by(RRRIP)],
                    &[n(0.0, 0.5, C(0)).by(RRRIP)],
                ],
            )
            .stays(&[n(2.5, 0.8, C(0)).by(SAGGING).db(-3.0)]),
        ],
    )
    .again(&[
        // ... Nessie: it dives, splash; toot, toot, toot, under water; and up she comes, a wave and a deep drone; tosses you, and has you
        // back on her nose, plop; goes under; click, an old camera; and the photograph flutters down
        own(
            &[
                n(-4.0, 0.4, C(0)).by(DRONES),
                n(-3.5, 0.4, S(1)).by(DRONES),
                n(-3.0, 0.4, S(2)).by(DRONES),
                n(-2.5, 0.45, C(2)).by(PFFT),
                n(-2.0, 0.3, C(1)).by(SPLAT),
                n(-1.5, 0.28, C(0)).by(DRONES),
                n(-1.06, 0.28, C(0)).by(DRONES),
                n(-0.68, 0.16, C(0)).by(DRONES),
            ],
            &[&[n(0.0, 0.3, C(0)).with(&[L(0)]).by(SPLAT), n(0.32, 0.6, L(0)).by(PANTS)]],
        )
        .act(&[
            n(0.95, 0.35, C(1)).by(WHISTLES_UP),
            n(1.4, 0.15, C(0)).by(STAC),
            n(2.05, 0.33, C(0)).by(SAGGING),
            n(2.45, 0.07, C(3)).by(STOP),
            n(2.54, 0.07, C(4)).by(STOP),
            n(2.75, 0.9, C(3)).by(FALLS).db(-6.0),
        ]),
        // ... it whizzes round its own piper, twice, and in under you; and there you sit on it: the longest, rudest noise there is; and
        // a last small one
        own(
            &[
                n(-4.0, 0.4, C(0)).by(DRONES),
                n(-3.5, 0.4, S(1)).by(DRONES),
                n(-3.0, 0.4, S(2)).by(DRONES),
                n(-2.5, 0.95, C(1)).by(PFFT),
                n(-1.5, 0.95, C(3)).by(PFFT).slur(),
            ],
            &[&[n(0.0, 0.14, C(0)).by(STOP)]],
        )
        .act(&[
            n(0.95, 0.85, L(0)).by(RUDE).db(2.0),
            n(2.75, 0.14, L(1)).by(STOP).db(-2.0),
        ])
        .under(-4.0),
    ]),
];
