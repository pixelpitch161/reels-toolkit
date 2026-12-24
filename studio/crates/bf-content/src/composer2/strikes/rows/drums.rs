//! The drums, the marimba and the kits. A drum has no notes to speak with, so its rows are written in pieces, strokes
//! and how far apart they fall.

use bf_sound::voice::engine2::play::{Mallet, Technique};

use super::P::{C, K, L, S, T};
use super::ways::{BOING, STAC, STOP};
use super::{N, OUT, Row, n, own, row};
use crate::composer2::idiom::Way;

/// The pieces of a kit, by their General MIDI numbers.
const KICK: super::P = K(36);
const STICKS: super::P = K(37);
const SNARE: super::P = K(38);
const RIM: super::P = K(40);
const FLOOR: super::P = K(41);
const LOW_TOM: super::P = K(45);
const HIGH_TOM: super::P = K(48);
const HAT: super::P = K(42);
const CRASH: super::P = K(49);
const RIDE: super::P = K(51);
const CUP: super::P = K(53);
/// A snare drum's head.
const HEAD: super::P = K(72);

/// A stick laid over the rim; the rim and the head together; the rim alone.
const CROSS: &[Way] = &[Way::Tech(Technique::CrossStick)];
const RIMSHOT: &[Way] = &[Way::Tech(Technique::Rimshot)];
const RIM_ALONE: &[Way] = &[Way::Tech(Technique::Rimshot), Way::At(1.0)];
/// Two strokes that are almost one, and three.
const FLAM: &[Way] = &[Way::Tech(Technique::Flam)];
const DRAG: &[Way] = &[Way::Tech(Technique::Drag)];
/// The snares off: a tap on tiptoe; a brush.
const TIPTOE: &[Way] = &[Way::Tech(Technique::SnaresOff)];
const BRUSH: &[Way] = &[Way::Tech(Technique::BrushSweep)];
/// A buzz, and one that grows.
const BUZZ: &[Way] = &[Way::Tech(Technique::PressRoll)];
const BUZZ_UP: &[Way] = &[Way::Tech(Technique::PressRoll), Way::Hairpin(0.15, 1.0)];
/// A roll, one that comes, and one that goes.
const ROLL: &[Way] = &[Way::Tech(Technique::Roll)];
const ROLL_UP: &[Way] = &[Way::Tech(Technique::Roll), Way::Hairpin(0.15, 1.0)];
const ROLL_AWAY: &[Way] = &[Way::Tech(Technique::Roll), Way::Hairpin(1.0, 0.1)];
/// The stick left lying on it: no ring at all.
const DEAD: &[Way] = &[Way::Tech(Technique::DeadStroke)];
/// A mallet's birch shaft, one wound hard, one wound soft.
const SHAFT: &[Way] = &[Way::Tech(Technique::CrossStick)];
const HARD: &[Way] = &[Way::Mallet(Mallet::HardYarn)];
const SOFT: &[Way] = &[Way::Mallet(Mallet::SoftYarn)];
const SNORES: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::SoftYarn),
    Way::Hairpin(0.2, 0.8),
];
/// A kettle struck with bare wood; one stopped with the hand at once; three strokes that are almost one.
const WOODEN: &[Way] = &[Way::Mallet(Mallet::TimpaniWood)];
const KNOCK: &[Way] = &[Way::Mallet(Mallet::TimpaniHard), Way::Stop];
const RATTLES: &[Way] = &[Way::Tech(Technique::Drag), Way::Mallet(Mallet::TimpaniHard)];
/// A kettle's pedal: up as it darts off; a roll lifted by a fifth; a stroke that falls from the sky; one that sags.
const SWOOP: &[Way] = &[Way::Slide(700.0)];
const LIFTS: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::TimpaniSoft),
    Way::Slide(700.0),
    Way::Hairpin(0.3, 1.0),
];
const FALLEN: &[Way] = &[Way::Mallet(Mallet::TimpaniHard), Way::Slide(-500.0)];
const PARKS: &[Way] = &[Way::Slide(-150.0)];
/// A cow, out of a kettle: up, and down again; and a clear high ring out of its middle.
const MOO: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::TimpaniSoft),
    Way::Slide(500.0),
];
const OOH: &[Way] = &[
    Way::Tech(Technique::Roll),
    Way::Mallet(Mallet::TimpaniSoft),
    Way::Slide(-500.0),
    Way::Hairpin(1.0, 0.3),
];
const CLEAR: &[Way] = &[Way::Tech(Technique::Harmonic(2))];
/// Something heavy that goes under; two strokes on a drum without its wires: a spring.
const SINKS: &[Way] = &[Way::Slide(-500.0)];
const TIPTOE_FLAM: &[Way] = &[Way::Tech(Technique::Flam), Way::Stop];
/// Paper that slides; sniffs, light as nothing; the wires alone, that swish.
const SLIDES: &[Way] = &[Way::Tech(Technique::BrushSweep), Way::Hairpin(0.3, 1.0)];
const SNIFFS: &[Way] = &[Way::Tech(Technique::SnaresOff), Way::Stop];
/// A rod with players on it that whirls: a rattle, and one that runs out; far below, a table that thinks about it.
const RATTLE: &[Way] = &[Way::Tech(Technique::Drag), Way::Tech(Technique::CrossStick)];
const FAR_ROLL: &[Way] = &[Way::Tech(Technique::Roll), Way::Hairpin(0.4, 0.4)];
/// A kettle that lows, briefly.
const SHORT_MOO: &[Way] = &[Way::Slide(300.0), Way::Hairpin(1.0, 0.4)];
/// A body in a net; a boot that hits nothing.
const SOFT_WIDE: &[Way] = &[Way::Hairpin(1.0, 0.4)];
const SWISH: &[Way] = &[Way::Tech(Technique::BrushSweep)];
/// A bare foot on wet soap: a squeak that shoots up.
const SQUEAKS: &[Way] = &[Way::Slide(900.0), Way::Hairpin(0.5, 1.0)];
/// What the endings of the ordinary attack of the DRUMS share.
const DRUMS_WIND: &[N] = &[
    n(-4.0, 0.4, SNARE).by(BUZZ_UP),
    n(-3.5, 0.15, CUP).by(STOP),
    n(-3.0, 0.15, STICKS).with(&[HIGH_TOM]).pan(-0.5),
    n(-2.75, 0.1, HAT).db(-8.0),
    n(-2.5, 0.15, STICKS).with(&[HIGH_TOM]).pan(0.5),
    n(-2.25, 0.1, HAT).db(-8.0),
    n(-2.0, 0.15, STICKS).with(&[HIGH_TOM]).pan(-0.5),
    n(-1.75, 0.1, HAT).db(-8.0),
    n(-1.5, 0.15, STICKS).with(&[HIGH_TOM]).pan(0.5),
    n(-1.32, 0.1, STICKS).db(1.0),
    n(-1.16, 0.1, STICKS).db(3.0),
    n(-1.0, 0.48, CRASH).by(ROLL_UP).db(-3.0),
];
const DRUMS_BLOWS: &[&[N]] = &[&[n(0.0, 0.45, CRASH).with(&[SNARE, RIDE]).by(STOP)]];

pub(super) const ROWS: [Row; 5] = [
    row(
        "DRUMS",
        [
            // Clap trap: a toy pops out: tink; four stiff hops behind you, its clockwork ticking; krr, krr, krr, its arms open;
            // CLAP, and you are flat; you spin like a coin, faster and softer; pop: round again; and it hops home
            own(DRUMS_WIND, DRUMS_BLOWS).stays(&[
                n(0.55, 0.2, RIDE),
                n(0.8, 0.2, RIDE).db(-1.0),
                n(1.0, 0.17, RIDE).db(-2.0),
                n(1.17, 0.15, RIDE).db(-3.0),
                n(1.31, 0.12, RIDE).db(-4.0),
                n(1.5, 0.2, HIGH_TOM),
                n(2.5, 0.15, STICKS).db(-3.0),
                n(3.0, 0.15, STICKS).db(-4.0),
                n(3.5, 0.15, STICKS).db(-5.0),
            ]),
            // HEAD EMPTY: a cork, its hat goes up; tink, tink: that is all there is in there; four quick steps, and it
            // jumps; plop, into your glass; and out goes what was in it: clank, clonk, brrr; and it claps in there
            own(
                &[
                    n(-3.5, 0.2, RIM).db(2.0),
                    n(-3.0, 0.3, CUP).db(-3.0),
                    n(-2.5, 0.3, CUP).db(-3.0),
                    n(-2.0, 0.12, STICKS),
                    n(-1.75, 0.12, STICKS),
                    n(-1.5, 0.12, STICKS),
                    n(-1.25, 0.12, STICKS),
                    n(-1.0, 0.45, HIGH_TOM).by(BUZZ_UP),
                ],
                &[&[n(0.0, 0.6, FLOOR).with(&[CRASH]).by(SINKS)]],
            )
            .act(&[
                n(0.6, 0.25, CUP).hard(),
                n(1.1, 0.2, STICKS).hard(),
                n(1.6, 0.3, SNARE).by(TIPTOE_FLAM),
                n(2.25, 0.2, CUP).by(STOP).db(-4.0),
                n(3.0, 0.2, CUP).by(STOP).db(-4.0),
                n(3.5, 0.2, CUP).by(STOP).db(-5.0),
            ]),
            // HAT TRICK: a hat; knock, knock, it is empty; it leaps; tok, over you; pop, pop: three hats; they change
            // places, and change, and change; one is lifted: nothing; a roll; and it was that one
            own(
                &[
                    n(-3.5, 0.2, RIM).db(2.0),
                    n(-3.0, 0.2, LOW_TOM).by(RIM_ALONE),
                    n(-2.5, 0.2, LOW_TOM).by(RIM_ALONE),
                    n(-1.5, 0.95, SNARE).by(BUZZ_UP),
                ],
                &[
                    &[
                        n(0.0, 0.3, FLOOR).by(DEAD),
                        n(0.5, 0.15, HIGH_TOM),
                        n(0.7, 0.15, HIGH_TOM),
                    ],
                    &[n(0.0, 0.9, KICK).with(&[CRASH, FLOOR])],
                ],
            )
            .stays(&[
                n(1.0, 0.25, SNARE).by(BRUSH),
                n(1.33, 0.2, SNARE).by(BRUSH),
                n(1.6, 0.17, SNARE).by(BRUSH),
                n(1.85, 0.12, STICKS).hard(),
                n(2.1, 0.8, SNARE).by(BUZZ_UP),
            ]),
            // ROUND OF APPLAUSE: it claps as it walks, slower, and slower; its clockwork runs down: nothing; something
            // creaks; and a clap as big as the page, that rings and rings; and the small one applauds: tink, tink
            own(
                &[
                    n(-4.0, 0.1, HAT).db(-7.0),
                    n(-3.5, 0.3, CUP),
                    n(-3.3, 0.1, HAT).db(-7.0),
                    n(-3.0, 0.3, RIDE).db(-3.0),
                    n(-2.55, 0.1, HAT).db(-7.0),
                    n(-2.0, 0.12, STICKS).db(-3.0),
                    n(-1.0, 0.2, FLOOR).by(BUZZ),
                    n(-0.77, 0.25, CRASH).by(ROLL_UP),
                ],
                &[&[n(0.0, 2.4, CRASH).with(&[KICK, RIDE])]],
            )
            .stays(&[
                n(1.5, 0.3, CUP).db(-2.0),
                n(2.0, 0.3, CUP).db(-2.0),
                n(2.5, 0.3, CUP).db(-2.0),
                n(3.0, 0.3, CUP).db(-2.0),
            ])
            .band(&[(-1.9, -1.0, OUT)]),
        ],
    )
    .again(&[
        // it claps on a piece of soap: a wet squeak, up and away; boing, on its own drum, boing, lower, and there it sits; and
        // it climbs down
        own(
            DRUMS_WIND,
            &[&[
                n(0.0, 0.2, CRASH).with(&[SNARE, RIDE]).by(STOP),
                n(0.24, 0.2, HIGH_TOM).by(SQUEAKS),
            ]],
        )
        .stays(&[
            n(1.0, 0.3, HIGH_TOM).by(BOING),
            n(1.7, 0.4, LOW_TOM).by(BOING).db(-1.0),
            n(2.6, 0.4, LOW_TOM).by(SINKS).db(-4.0),
        ]),
        // its cymbals are a shell, and something stirs in it, a dry little rattle; it opens, and shimmers; SNAP, on the finger that
        // wanted the pearl; it rattles about; and clack, they are cymbals again
        own(DRUMS_WIND, &[&[n(0.0, 0.4, CRASH).with(&[SNARE, RIDE]).by(STOP)]]).stays(&[
            n(0.45, 0.07, STICKS).db(-4.0),
            n(0.55, 0.07, STICKS).db(-4.0),
            n(0.65, 0.07, STICKS).db(-3.0),
            n(0.78, 1.1, RIDE).by(ROLL_UP).db(-2.0),
            n(1.95, 0.1, SNARE).by(RIMSHOT).db(3.0),
            n(2.12, 0.07, STICKS).db(-3.0),
            n(2.22, 0.07, STICKS).db(-3.0),
            n(2.32, 0.07, STICKS).db(-4.0),
            n(2.42, 0.07, STICKS).db(-5.0),
            n(2.6, 0.1, CRASH).with(&[HAT]).by(STOP),
        ]),
    ]),
    row(
        "SNARE DRUM",
        [
            // Paradiddle: a woodpecker: tap, tap behind its ball; it looks out; heels; and it pecks: tok, tok, tok, TOK, and is stuck:
            // it quivers; it tugs; and tugs; and off, like a cork
            own(
                &[
                    n(-3.75, 0.15, HEAD).by(CROSS).db(-3.0),
                    n(-3.25, 0.15, HEAD).by(CROSS).db(-3.0),
                    n(-3.0, 0.2, HEAD).by(RIM_ALONE).db(-1.0),
                    n(-2.0, 0.2, HEAD).by(CROSS),
                    n(-1.5, 0.95, HEAD).by(BUZZ_UP).db(-4.0),
                ],
                &[
                    &[n(0.0, 0.2, HEAD).by(CROSS)],
                    &[n(0.0, 0.2, HEAD).by(CROSS)],
                    &[n(0.0, 0.2, HEAD).by(CROSS)],
                    &[n(0.0, 0.16, HEAD).by(RIMSHOT), n(0.18, 0.28, HEAD).by(BUZZ)],
                ],
            )
            .stays(&[
                n(2.02, 0.3, HEAD).by(SLIDES).db(-2.0),
                n(2.5, 0.4, HEAD).by(SLIDES).db(-1.0),
                n(3.2, 0.15, HEAD).by(RIM_ALONE).db(1.0),
            ]),
            // FLAM: a mouse trap slides in, clack; sniff sniff, a hop; sniff sniff, a hop; sniff sniff, a hop, nearer; tick, hardly a tap;
            // and nothing; and nothing; SNAP, all it has; bonk, the cheese; and it flies off: plop, boing
            own(
                &[
                    n(-4.0, 0.45, HEAD).by(SLIDES),
                    n(-3.5, 0.15, HEAD).by(RIM_ALONE),
                    n(-3.25, 0.08, HEAD).by(SNIFFS).db(-6.0),
                    n(-3.12, 0.08, HEAD).by(SNIFFS).db(-6.0),
                    n(-3.0, 0.2, HEAD).by(TIPTOE).db(-2.0),
                    n(-2.25, 0.08, HEAD).by(SNIFFS).db(-5.0),
                    n(-2.12, 0.08, HEAD).by(SNIFFS).db(-5.0),
                    n(-2.0, 0.2, HEAD).by(TIPTOE).db(-1.0),
                    n(-1.25, 0.08, HEAD).by(SNIFFS).db(-4.0),
                    n(-1.12, 0.08, HEAD).by(SNIFFS).db(-4.0),
                    n(-1.0, 0.2, HEAD).by(TIPTOE),
                ],
                &[&[n(0.0, 0.1, HEAD).by(TIPTOE).soft()], &[n(0.0, 0.7, HEAD).by(RIMSHOT)]],
            )
            .stays(&[
                n(2.0, 0.25, HEAD).by(DEAD),
                n(2.5, 0.12, HEAD).by(RIM_ALONE),
                n(2.65, 0.5, HEAD).by(BUZZ).db(-4.0),
            ])
            .band(&[(0.1, 0.95, -30.0)])
            .under(-4.0),
            // RIMSHOT: whack; up it goes, and round the rim, and round, softer; it lies there; creak; creak; the stick looks at it; tick, the
            // smallest of pushes; swish, the net
            own(
                &[
                    n(-4.0, 0.9, HEAD).by(BRUSH),
                    n(-2.0, 0.2, HEAD).by(TIPTOE),
                    n(-1.0, 0.4, HEAD).by(BRUSH),
                ],
                &[&[n(0.0, 0.6, HEAD).by(RIM_ALONE), n(0.17, 0.4, HEAD).by(DRAG)]],
            )
            .stays(&[
                n(1.0, 0.15, HEAD).by(RIM_ALONE).pan(-0.8),
                n(1.2, 0.12, HEAD).by(RIM_ALONE).db(-2.0).pan(-0.3),
                n(1.4, 0.15, HEAD).by(RIM_ALONE).db(-2.0).pan(0.3),
                n(1.65, 0.12, HEAD).by(RIM_ALONE).db(-4.0).pan(0.8),
                n(1.9, 0.15, HEAD).by(RIM_ALONE).db(-5.0).pan(0.2),
                n(2.35, 0.1, HEAD).by(SNIFFS).db(-6.0),
                n(2.65, 0.1, HEAD).by(SNIFFS).db(-6.0),
                n(3.0, 0.1, HEAD).by(TIPTOE),
                n(3.15, 0.7, HEAD).by(BRUSH).db(2.0),
            ])
            .band(&[(2.1, 3.9, -9.0)]),
            // CHAINSAW: a roll that is no roll, louder and louder; it bites, and bites, right round you; nothing; and your piece drops one
            // centimetre: clonk
            own(
                &[n(-4.0, 1.9, HEAD).by(BUZZ_UP), n(-2.0, 1.45, HEAD).by(BUZZ_UP)],
                &[
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                    &[n(0.0, 0.45, HEAD).by(BUZZ)],
                ],
            )
            .stays(&[n(2.75, 0.3, HEAD).by(RIM_ALONE)]),
        ],
    )
    .again(&[
        // it pecks at an egg, on the rim, like china; crack; two tiny taps: somebody hops out; and runs after it, on two quick feet
        own(
            &[
                n(-3.75, 0.15, HEAD).by(CROSS).db(-3.0),
                n(-3.25, 0.15, HEAD).by(CROSS).db(-3.0),
                n(-3.0, 0.2, HEAD).by(RIM_ALONE).db(-1.0),
                n(-2.0, 0.2, HEAD).by(CROSS),
                n(-1.5, 0.95, HEAD).by(BUZZ_UP).db(-4.0),
            ],
            &[
                &[n(0.0, 0.2, HEAD).by(TIPTOE_FLAM)],
                &[n(0.0, 0.2, HEAD).by(TIPTOE_FLAM)],
                &[n(0.0, 0.2, HEAD).by(TIPTOE_FLAM)],
                &[n(0.0, 0.1, HEAD).by(RIM_ALONE), n(0.12, 0.3, HEAD).by(DRAG)],
            ],
        )
        .stays(&[
            n(1.95, 0.06, HEAD).by(SNIFFS),
            n(2.04, 0.06, HEAD).by(SNIFFS),
            n(2.5, 0.06, HEAD).by(SNIFFS).db(-2.0),
            n(2.62, 0.06, HEAD).by(RIM_ALONE).db(-4.0),
            n(2.75, 0.06, HEAD).by(SNIFFS).db(-2.0),
            n(2.87, 0.06, HEAD).by(RIM_ALONE).db(-4.0),
            n(3.0, 0.06, HEAD).by(SNIFFS).db(-4.0),
            n(3.12, 0.06, HEAD).by(RIM_ALONE).db(-6.0),
            n(3.25, 0.06, HEAD).by(SNIFFS).db(-6.0),
            n(3.37, 0.06, HEAD).by(RIM_ALONE).db(-8.0),
        ]),
        // it builds: clonk, the roof is on; tok, a door; tok, a perch; TOK, and it has moved in; and then it all rattles; and off
        // they go, bird and roof
        own(
            &[
                n(-3.75, 0.15, HEAD).by(CROSS).db(-3.0),
                n(-3.25, 0.15, HEAD).by(CROSS).db(-3.0),
                n(-3.0, 0.2, HEAD).by(RIM_ALONE).db(-1.0),
                n(-2.0, 0.2, HEAD).by(CROSS),
                n(-1.5, 0.95, HEAD).by(BUZZ_UP).db(-4.0),
            ],
            &[
                &[n(0.0, 0.35, HEAD).by(FLAM)],
                &[n(0.0, 0.2, HEAD).by(CROSS)],
                &[n(0.0, 0.2, HEAD).by(CROSS)],
                &[n(0.0, 0.3, HEAD).by(RIMSHOT)],
            ],
        )
        .stays(&[
            n(2.4, 0.42, HEAD).by(ROLL_UP).db(-2.0),
            n(2.85, 0.25, HEAD).by(RIMSHOT).db(1.0),
        ]),
    ]),
    row(
        "BASS DRUM",
        [
            // Kick drum, by where the ball goes: thump, a boot; a kick, low over the grass; into the goal, soft and wide; and the net
            // throws you back
            own(
                &[
                    n(-3.5, 0.3, C(2)).by(DEAD),
                    n(-3.0, 0.24, C(2)).by(DEAD),
                    n(-2.0, 0.5, C(0)),
                ],
                &[&[n(0.0, 0.7, L(0)).with(&[C(0)]).by(SOFT_WIDE)]],
            )
            .stays(&[n(0.5, 0.45, C(3)).by(ROLL_AWAY)]),
            // FOUL PLAY: it runs up, quicker, and slides, studs first: oof; and once more; and a blind mole blows his whistle, and shows you
            // the card: tock; tock
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(DEAD),
                    n(-3.5, 0.3, C(0)).by(DEAD),
                    n(-3.0, 0.24, C(1)).by(DEAD),
                    n(-2.5, 0.24, C(1)).by(DEAD),
                    n(-2.0, 0.24, C(2)).by(DEAD).hard(),
                    n(-1.75, 1.2, C(3)).by(ROLL_UP).db(-6.0),
                ],
                &[
                    &[n(0.0, 0.17, C(4)).by(CROSS), n(0.18, 0.3, C(0))],
                    &[n(0.0, 0.5, C(5)).by(ROLL)],
                ],
            )
            .stays(&[
                n(0.5, 0.4, C(6)).by(ROLL),
                n(2.0, 0.2, C(4)).by(CROSS),
                n(3.0, 0.2, C(4)).by(CROSS).db(-3.0),
            ]),
            // FOOSBALL: shunk, a steel rod; shunk, another, lower; tick; tack; they rattle, and hold their breath; and whirl: TOCK, and the
            // far men, tock, a bit softer; TOCK, tock; it runs out; the ball rolls; and rolls; CLONK, goal; it rumbles through the table;
            // and there it is again: clack
            own(
                &[
                    n(-4.0, 0.3, C(6)).by(CROSS).hard(),
                    n(-3.5, 0.3, C(4)).by(CROSS).hard(),
                    n(-3.0, 0.12, C(5)).by(CROSS),
                    n(-2.0, 0.12, C(4)).by(CROSS),
                    n(-1.0, 0.48, C(5)).by(RATTLE),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(3)).by(WOODEN),
                        n(0.16, 0.14, C(5)).by(CROSS).db(-5.0),
                        n(0.33, 0.12, C(6)).by(RATTLE).db(-8.0),
                    ],
                    &[
                        n(0.0, 0.14, C(4)).by(WOODEN),
                        n(0.16, 0.14, C(6)).by(CROSS).db(-5.0),
                        n(0.33, 0.12, C(6)).by(RATTLE).db(-8.0),
                    ],
                    &[
                        n(0.0, 0.14, C(2)).by(WOODEN),
                        n(0.16, 0.14, C(5)).by(CROSS).db(-5.0),
                        n(0.33, 0.12, C(6)).by(RATTLE).db(-8.0),
                    ],
                    &[
                        n(0.0, 0.14, C(5)).by(WOODEN),
                        n(0.16, 0.14, C(6)).by(CROSS).db(-5.0),
                        n(0.33, 0.12, C(6)).by(RATTLE).db(-8.0),
                    ],
                ],
            )
            .stays(&[
                n(2.05, 0.85, C(4)).by(FAR_ROLL).db(-7.0),
                n(3.0, 0.25, L(0)).with(&[C(1)]).by(DEAD).db(1.0).hard(),
                n(3.2, 0.28, C(0)).by(FAR_ROLL).db(-6.0),
                n(3.5, 0.15, C(5)).by(CROSS),
            ]),
            // SUDDEN DEATH: it is kept up: one, two, three, four; the volley, right at us; it slides down the glass
            own(
                &[n(-4.0, 1.8, C(2)).by(ROLL_UP), n(-2.0, 1.45, C(3)).by(ROLL_UP)],
                &[
                    &[n(0.0, 0.4, C(2)).with(&[L(0)])],
                    &[n(0.0, 0.4, C(4))],
                    &[n(0.0, 0.4, C(5))],
                    &[n(0.0, 0.4, C(6))],
                    &[n(0.0, 1.0, L(0)).with(&[C(2)]).by(FLAM)],
                ],
            )
            .stays(&[
                n(2.75, 0.2, C(6)).by(CROSS).db(-2.0),
                n(3.0, 0.2, C(5)).by(CROSS).db(-3.0),
                n(3.25, 0.2, C(4)).by(CROSS).db(-4.0),
                n(3.5, 0.3, C(1)).by(DEAD).db(-2.0),
            ]),
        ],
    )
    .again(&[
        // ... a giant football: it drops; boom, boom, boom, it is pumped up on the drum; a kick; it rolls nearer; the deepest boom of
        // all; you run on top of it, quick, quick; pfff, it whizzes off; you are back, thud; and it hangs on your head, empty
        own(
            &[
                n(-3.65, 0.1, C(4)).by(DEAD).db(-3.0),
                n(-3.5, 0.4, C(1)),
                n(-3.0, 0.4, C(2)),
                n(-2.5, 0.4, C(3)),
                n(-2.0, 0.3, C(0)).by(DEAD).db(2.0),
                n(-1.65, 1.1, C(0)).by(ROLL_UP).db(-2.0),
            ],
            &[&[n(0.0, 0.9, C(-1)).with(&[L(0)]).by(SOFT_WIDE).hard()]],
        )
        .act(&[
            n(0.55, 0.08, C(3)).by(DEAD).db(-5.0),
            n(0.8, 0.08, C(4)).by(DEAD).db(-5.0),
            n(1.05, 0.08, C(3)).by(DEAD).db(-5.0),
            n(1.3, 0.08, C(4)).by(DEAD).db(-5.0),
            n(1.55, 0.08, C(3)).by(DEAD).db(-5.0),
            n(1.8, 0.08, C(4)).by(DEAD).db(-5.0),
            n(2.05, 0.5, C(6)).by(SWISH),
            n(2.66, 0.16, C(1)).by(DEAD),
            n(3.1, 0.3, C(2)).by(SOFT_WIDE).db(-1.0),
        ])
        .alone(&[n(2.05, 0.9, C(6)).by(SWISH), n(3.1, 0.3, C(2)).by(SOFT_WIDE).db(-1.0)]),
        // it misses the ball: swish; and slap, its boot is in your face, sole first; clack, it falls down; and somebody hops after it,
        // hop hop hop hop hop; stamp, in; and off home
        own(
            &[
                n(-3.5, 0.3, C(2)).by(DEAD),
                n(-3.0, 0.24, C(2)).by(DEAD),
                n(-2.0, 0.4, C(6)).by(SWISH),
            ],
            &[&[n(0.0, 0.16, C(2)).with(&[C(3)]).by(DEAD)]],
        )
        .stays(&[
            n(1.0, 0.14, C(4)).by(CROSS),
            n(1.2, 0.1, C(3)).by(DEAD).db(-4.0),
            n(1.35, 0.1, C(3)).by(DEAD).db(-4.0),
            n(1.5, 0.1, C(4)).by(DEAD).db(-4.0),
            n(1.65, 0.1, C(3)).by(DEAD).db(-4.0),
            n(1.8, 0.1, C(4)).by(DEAD).db(-4.0),
            n(2.0, 0.25, C(1)).by(DEAD),
            n(2.5, 0.15, C(2)).by(DEAD).db(-3.0),
            n(3.0, 0.15, C(2)).by(DEAD).db(-5.0),
            n(3.5, 0.15, C(2)).by(DEAD).db(-7.0),
        ]),
    ]),
    row(
        "TIMPANI",
        [
            // Abduction: bom, bom: it strikes itself; it darts off; its light lifts you, roll and pedal; dropped; the cow lands on your
            // head; and is fetched
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(KNOCK),
                    n(-3.0, 0.2, C(-1)).by(KNOCK),
                    n(-2.5, 0.4, C(0)).by(SWOOP),
                    n(-2.0, 1.45, C(0)).by(LIFTS),
                ],
                &[&[n(0.0, 0.45, C(1)).by(WOODEN)], &[n(0.0, 0.2, C(2)).by(RATTLES)]],
            )
            .stays(&[n(1.9, 0.9, C(0)).by(LIFTS).db(-3.0)]),
            // HOLY COW: bom, bom; swallowed: gulp, gulp; it stirs; four hooves at once; moo; and the costume bursts
            own(
                &[
                    n(-3.5, 0.2, L(0)).by(KNOCK),
                    n(-3.0, 0.2, L(2)).by(KNOCK),
                    n(-2.1, 0.55, C(0)).by(LIFTS),
                    n(-1.5, 0.2, C(-1)).by(DEAD).hard(),
                    n(-1.0, 0.2, C(-2)).by(DEAD).hard(),
                    n(-0.75, 0.2, C(-1)).by(DEAD),
                ],
                &[&[n(0.0, 0.9, L(0)).with(&[L(2), C(2)]).by(HARD)]],
            )
            .stays(&[
                n(1.0, 0.5, C(-1)).by(MOO),
                n(1.5, 0.8, C(0)).by(OOH).slur(),
                n(2.75, 0.15, C(2)).by(DEAD).hard(),
            ]),
            // CROP CIRCLE: once round the field; four rounds are stamped; it backs up, and parks on you; a bit more to the left; up it
            // goes, and what it pressed is a cow's face, that shines, and winks; moo, moo
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(KNOCK),
                    n(-3.0, 0.2, C(1)).by(KNOCK),
                    n(-2.0, 0.45, C(-1)).by(ROLL_UP),
                    n(-1.55, 0.45, C(-1)).by(ROLL_AWAY),
                    n(-1.0, 0.12, C(1)).by(DEAD).pan(-0.6),
                    n(-0.88, 0.12, C(1)).by(DEAD).pan(-0.2),
                    n(-0.75, 0.12, C(1)).by(DEAD).pan(0.2),
                    n(-0.63, 0.12, C(1)).by(DEAD).pan(0.6),
                ],
                &[
                    &[n(0.0, 0.2, C(1)).by(KNOCK), n(0.25, 0.5, C(1)).by(PARKS)],
                    &[n(0.0, 0.2, C(-1)).by(KNOCK), n(0.25, 0.4, C(-1)).by(PARKS)],
                ],
            )
            .stays(&[
                n(1.62, 0.36, C(-1)).by(SWOOP),
                n(2.0, 0.5, C(2)).by(CLEAR),
                n(2.6, 0.12, C(2)).by(CLEAR).db(1.0),
                n(2.78, 0.2, C(-1)).by(MOO).db(-3.0),
                n(3.0, 0.5, C(0)).by(OOH).db(-3.0),
            ]),
            // MOTHERSHIP: the little one calls; something far below rolls nearer; two strokes of its own mallets; and nothing at all; and you
            // fall out of the sky, each with a piece of a cow: horns, that low; a bell, clonk clonk; a tail, swish swish; and the light looks
            // for its calf; it is the right one: moo
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(SOFT),
                    n(-3.25, 0.2, C(0)).by(SOFT),
                    n(-3.0, 0.2, C(2)).by(SOFT),
                    n(-2.5, 0.48, L(0)).by(ROLL_UP),
                    n(-2.0, 0.45, L(0)).by(WOODEN).hard(),
                    n(-1.5, 0.6, L(0)).by(PARKS).hard(),
                ],
                &[
                    &[n(0.0, 0.24, C(2)).by(FALLEN), n(0.26, 0.22, C(0)).by(SHORT_MOO)],
                    &[
                        n(0.0, 0.24, C(1)).by(FALLEN),
                        n(0.26, 0.1, C(3)).by(DEAD),
                        n(0.38, 0.1, C(3)).by(DEAD).db(-4.0),
                    ],
                    &[n(0.0, 0.24, C(0)).by(FALLEN), n(0.26, 0.2, C(2)).by(ROLL_AWAY).db(-3.0)],
                    &[n(0.0, 0.24, L(0)).by(FALLEN), n(0.26, 0.5, C(0)).by(SHORT_MOO)],
                ],
            )
            .stays(&[
                n(2.0, 1.2, C(0)).by(LIFTS).db(-4.0),
                n(3.25, 0.5, C(0)).by(OOH).db(-3.0),
            ])
            .band(&[(-0.9, -0.5, OUT)]),
        ],
    )
    .again(&[
        // the second time a tractor falls on you: a crash, and a small bell in it; its engine coughs, tuk, tuk, tuk, tuk, and off
        // it goes, faster and faster, right over you: bump
        own(
            &[
                n(-3.5, 0.2, C(0)).by(KNOCK),
                n(-3.0, 0.2, C(-1)).by(KNOCK),
                n(-2.5, 0.4, C(0)).by(SWOOP),
                n(-2.0, 1.45, C(0)).by(LIFTS),
            ],
            &[
                &[n(0.0, 0.45, C(1)).by(WOODEN)],
                &[
                    n(0.0, 0.2, C(-1)).with(&[C(0)]).by(RATTLES),
                    n(0.22, 0.25, C(2)).by(CLEAR),
                ],
            ],
        )
        .stays(&[
            n(1.0, 0.1, C(-1)).by(KNOCK).db(-2.0),
            n(1.25, 0.1, C(-1)).by(KNOCK).db(-3.0),
            n(1.5, 0.1, C(-1)).by(KNOCK).db(-2.0),
            n(1.75, 0.1, C(-1)).by(KNOCK).db(-3.0),
            n(1.93, 0.1, C(0)).by(KNOCK).db(-2.0),
            n(2.09, 0.1, C(0)).by(KNOCK).db(-3.0),
            n(2.3, 0.1, C(-1)).with(&[C(0)]).by(WOODEN),
            n(2.46, 0.1, C(0)).by(KNOCK).db(-5.0),
            n(2.6, 0.1, C(0)).by(KNOCK).db(-8.0),
            n(2.74, 0.1, C(0)).by(KNOCK).db(-11.0),
        ]),
        // the third time you are dropped in a pail of milk: it slides in under you, tin, and stops, clonk; SPLASH; the handle
        // comes down, clonk; it drips; and the light comes for its pail
        own(
            &[
                n(-3.5, 0.2, C(0)).by(KNOCK),
                n(-3.0, 0.2, C(-1)).by(KNOCK),
                n(-2.5, 0.4, C(0)).by(SWOOP),
                n(-2.0, 1.1, C(1)).by(LIFTS).db(-2.0),
                n(-0.8, 0.14, C(2)).by(WOODEN),
            ],
            &[
                &[n(0.0, 0.45, C(-1)).with(&[C(0)]).by(FALLEN)],
                &[n(0.0, 0.2, C(2)).with(&[C(1)]).by(WOODEN)],
            ],
        )
        .stays(&[
            n(1.0, 0.08, C(2)).by(KNOCK).db(-6.0),
            n(1.3, 0.08, C(1)).by(KNOCK).db(-8.0),
            n(1.6, 0.08, C(2)).by(KNOCK).db(-9.0),
            n(1.9, 0.7, C(0)).by(LIFTS).db(-3.0),
        ]),
    ]),
    row(
        "MARIMBA",
        [
            // The marble, and three things to do with it. The high striker: tok, two bars up, and down again; TOK, six, and down again;
            // TOK, and all the way up: DING, and you are the bell; ding; ding; and it all clatters off the table
            own(
                &[
                    n(-3.0, 0.12, C(0)).by(SHAFT),
                    n(-2.87, 0.1, S(0)).db(-3.0),
                    n(-2.75, 0.1, S(1)).db(-3.0),
                    n(-2.6, 0.1, S(0)).db(-5.0),
                    n(-2.0, 0.12, C(0)).by(SHAFT).db(1.0),
                    n(-1.9, 0.08, S(0)).db(-2.0),
                    n(-1.82, 0.08, S(1)).db(-2.0),
                    n(-1.74, 0.08, S(2)).db(-2.0),
                    n(-1.66, 0.08, S(3)).db(-2.0),
                    n(-1.58, 0.08, S(4)).db(-2.0),
                    n(-1.5, 0.1, S(5)).db(-2.0),
                    n(-1.36, 0.1, S(3)).db(-5.0),
                    n(-1.22, 0.1, S(1)).db(-6.0),
                    n(-1.0, 0.06, C(0)).by(SHAFT).db(2.0),
                    n(-0.93, 0.06, S(0)),
                    n(-0.875, 0.06, S(1)),
                    n(-0.82, 0.06, S(2)),
                    n(-0.765, 0.06, S(3)),
                    n(-0.71, 0.06, S(4)),
                    n(-0.655, 0.06, S(5)),
                    n(-0.6, 0.06, S(6)),
                    n(-0.545, 0.06, S(7)),
                ],
                &[&[n(0.0, 0.45, C(3)).with(&[S(8), T(0)]).by(HARD)]],
            )
            .stays(&[
                n(0.5, 0.45, C(3)).with(&[T(0)]).by(HARD).db(-2.0),
                n(1.0, 0.8, C(3)).with(&[T(0)]).by(HARD).db(-4.0),
                n(3.0, 0.06, C(0)).by(SHAFT).db(-2.0),
                n(3.1, 0.06, C(2)).by(SHAFT).db(-3.0),
                n(3.21, 0.06, C(1)).by(SHAFT).db(-4.0),
                n(3.33, 0.06, C(3)).by(SHAFT).db(-6.0),
                n(3.47, 0.06, C(0)).by(SHAFT).db(-8.0),
            ]),
            // WHACK-A-MOLE: you look out of a hole; and out of another; and out of the next; and whack, whack, whack
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.0, 0.2, C(3)).by(STAC),
                    n(-2.0, 0.2, C(1)).by(STAC),
                    n(-1.0, 0.45, C(4)).by(ROLL_UP),
                ],
                &[
                    &[n(0.0, 0.14, C(3)).by(SHAFT), n(0.15, 0.6, C(2)).by(ROLL)],
                    &[n(0.0, 0.14, C(4)).by(SHAFT), n(0.15, 0.6, C(1)).by(ROLL)],
                    &[n(0.0, 0.14, C(2)).by(SHAFT), n(0.15, 0.9, C(0)).by(ROLL)],
                ],
            ),
            // DEAD STROKE: a sloth, for once in a hurry; ever so softly it is laid on; and it goes back to sleep
            own(
                &[
                    n(-4.0, 0.4, C(1)).by(SOFT).db(-2.0),
                    n(-3.0, 0.4, C(0)).by(SOFT).db(-3.0),
                    n(-2.0, 0.4, C(-1)).by(SOFT).db(-6.0),
                ],
                &[&[n(0.0, 0.3, C(-1)).by(DEAD).soft()]],
            )
            .stays(&[
                n(2.0, 0.6, C(-2)).by(SNORES).db(-3.0),
                n(3.0, 0.6, C(-1)).by(SNORES).db(-4.0),
            ])
            .under(-5.0)
            .band(&[(-1.5, 1.9, -14.0)]),
            // FIVE OCTAVES: a toy, three notes; an armful; and the whole of it, from the top to the bottom
            own(
                &[
                    n(-4.0, 0.2, C(6)).by(SHAFT),
                    n(-3.0, 0.2, C(5)).by(SHAFT),
                    n(-2.75, 0.2, C(6)).by(SHAFT),
                    n(-2.5, 0.2, C(7)).by(SHAFT),
                    n(-2.0, 1.45, C(3)).by(ROLL_UP),
                ],
                &[
                    &[n(0.0, 0.45, C(6)).with(&[C(5), C(4)]).by(HARD)],
                    &[n(0.0, 0.45, C(4)).with(&[C(3), C(2)]).by(HARD)],
                    &[n(0.0, 0.45, C(2)).with(&[C(1), C(0)]).by(HARD)],
                    &[n(0.0, 1.2, C(0)).with(&[C(-1), C(-2)]).by(HARD)],
                ],
            ),
        ],
    )
    .again(&[
        // tin cans: clack-clack, clack-clack, clack: there they stand; the marble rolls, bonk, off the cushion; and all of them at
        // once; clonk, one on your neighbour's head; and clonk, one on yours, that rings
        own(
            &[
                n(-3.5, 0.08, C(2)).by(SHAFT),
                n(-3.38, 0.08, C(3)).by(SHAFT),
                n(-3.0, 0.08, C(2)).by(SHAFT),
                n(-2.88, 0.08, C(3)).by(SHAFT),
                n(-2.5, 0.12, C(4)).by(SHAFT),
                n(-2.3, 1.15, C(0)).by(ROLL_UP).db(-4.0),
                n(-1.1, 0.14, C(-1)).by(SOFT),
                n(-0.92, 0.38, C(1)).by(ROLL_UP).db(-2.0),
            ],
            &[&[
                n(0.0, 0.09, C(4)).with(&[C(3), C(2)]).by(SHAFT),
                n(0.1, 0.09, C(3)).with(&[C(1)]).by(SHAFT),
                n(0.2, 0.09, C(2)).by(SHAFT),
                n(0.31, 0.12, C(0)).by(SHAFT),
            ]],
        )
        .stays(&[
            n(1.0, 0.2, C(1)).by(SHAFT).db(1.0),
            n(2.0, 0.5, C(3)).with(&[T(0)]).by(HARD),
        ]),
        // and the marble run: its bars roll out over the page; knock, a marble; and it plays every one of them, down, round, and up;
        // bonk, dull: there it lies, in your place; knock, your neighbour; and you push it off: bump
        own(
            &[
                n(-4.0, 0.08, S(0)).db(-3.0),
                n(-3.9, 0.08, S(1)).db(-3.0),
                n(-3.8, 0.08, S(2)).db(-3.0),
                n(-3.7, 0.08, S(3)).db(-3.0),
                n(-3.6, 0.08, S(4)).db(-3.0),
                n(-3.5, 0.08, S(5)).db(-3.0),
                n(-3.4, 0.08, S(6)).db(-3.0),
                n(-3.3, 0.08, S(7)).db(-3.0),
                n(-3.2, 0.08, S(8)).db(-3.0),
                n(-2.5, 0.15, C(0)).by(SHAFT).hard(),
                n(-2.3, 0.14, S(7)),
                n(-2.15, 0.14, S(6)),
                n(-2.0, 0.14, S(5)),
                n(-1.85, 0.14, S(4)),
                n(-1.7, 0.14, S(3)),
                n(-1.55, 0.14, S(2)),
                n(-1.4, 0.14, S(3)),
                n(-1.25, 0.14, S(4)),
                n(-1.1, 0.14, S(5)),
                n(-0.95, 0.14, S(6)),
                n(-0.8, 0.14, S(7)),
            ],
            &[&[n(0.0, 0.3, C(-1)).with(&[C(0)]).by(SOFT)]],
        )
        .stays(&[n(1.0, 0.15, C(0)).by(SHAFT), n(2.6, 0.2, C(-1)).by(SOFT).db(-2.0)]),
    ]),
];
