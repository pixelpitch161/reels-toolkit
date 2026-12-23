//! The brass.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{OUT, Row, by_path, n, own, row};
use crate::composer2::idiom::Way;

/// The band steps back for a voice that is alone in the picture.
const ALONE: f64 = -8.0;
/// A French horn with the hand in the bell.
const STOPPED: &[Way] = &[Way::Mute(Mute::Stopped)];
const STOPPED_TICK: &[Way] = &[Way::Mute(Mute::Stopped), Way::Stop];
/// Fire: the tongue rolled, out of nothing and at full.
const FIRE: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(1.0, 0.5)];
/// A cough into the horn.
const COUGH: &[Way] = &[Way::Tongue(Technique::Breath), Way::Tech(Technique::Flutter), Way::Stop];
/// A note through a far door.
const FAR: &[Way] = &[Way::Mute(Mute::Practice)];
/// A long slide down to where it lands, and one that goes on down into nothing.
const SMEAR: &[Way] = &[Way::Scoop(-500.0)];
const WHISTLES: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(-1200.0), Way::Hairpin(0.5, 1.0)];
/// The sad trombone's: each wah opens and shuts, the last one sinks.
const SAD: &[Way] = &[Way::Plunger(0.9, 0.1), Way::Slide(-60.0)];
const SADDEST: &[Way] = &[Way::Plunger(1.0, 0.0), Way::Slide(-350.0), Way::Vibrato(45.0)];
/// A tongue on the glass, and off it.
const LICK: &[Way] = &[Way::Slide(350.0), Way::Tech(Technique::HalfValve)];

pub(super) const ROWS: [Row; 12] = [
    row(
        "TRUMPET",
        [
            // Valve combo: it is cocked on the eighths; three blasts, and the last falls off
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(POP),
                    n(-3.0, 0.2, C(1)).by(POP),
                    n(-2.5, 0.2, C(2)).by(POP),
                    n(-1.0, 0.45, C(2)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.3, C(0))],
                    &[n(0.0, 0.3, C(2))],
                    &[n(0.0, 0.9, C(3)).by(DROPS)],
                ],
            ),
            // FANFARE: a herald, then a ring of heralds round the one it is about
            own(
                &[
                    n(-3.0, 0.7, C(0)),
                    n(-2.25, 0.2, C(0)).by(STAC),
                    n(-2.0, 0.7, C(1)),
                    n(-1.25, 0.2, C(2)).by(STAC),
                    n(-1.0, 0.22, C(2)).by(STAC),
                    n(-0.75, 0.22, C(2)).by(STAC),
                ],
                &[&[n(0.0, 0.17, C(2)).by(STAC), n(0.2, 1.1, C(3)).by(SHAKE)]],
            )
            .stays(&[
                n(1.5, 0.2, C(2)).by(STAC).pan(-0.7),
                n(2.0, 0.2, C(2)).by(STAC).pan(0.7),
                n(2.5, 0.2, C(3)).by(STAC).pan(-0.7),
                n(3.0, 0.7, C(4)).pan(0.7),
            ]),
            // DOUBLE TONGUE: it licks the bell once a beat; two wet slaps, ta-ka-ta-ka
            own(
                &[
                    n(-4.0, 0.5, C(0)).by(LICK),
                    n(-3.0, 0.5, C(0)).by(LICK),
                    n(-2.0, 0.5, C(1)).by(LICK),
                    n(-1.0, 0.12, C(2)).by(STOP),
                    n(-0.83, 0.12, C(2)).by(KA),
                    n(-0.67, 0.12, C(2)).by(STOP),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(1)).by(STOP),
                        n(0.125, 0.12, C(1)).by(KA),
                        n(0.25, 0.12, C(1)).by(STOP),
                        n(0.375, 0.5, C(1)).by(SPLAT),
                    ],
                    &[
                        n(0.0, 0.12, C(0)).by(STOP),
                        n(0.125, 0.12, C(0)).by(KA),
                        n(0.25, 0.12, C(0)).by(STOP),
                        n(0.375, 0.7, C(0)).by(SPLAT),
                    ],
                ],
            ),
            // HIGH C: a ledger line slams in on every beat, higher each; the note on top of them burns
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(STOP).hard(),
                    n(-3.0, 0.3, C(1)).by(STOP).hard(),
                    n(-2.0, 0.3, C(2)).by(STOP).hard(),
                    n(-1.0, 0.45, C(3)).by(COMES),
                ],
                &[&[n(0.0, 2.5, T(0)).by(SHAKE)]],
            ),
        ],
    ),
    row(
        "CORNET",
        [
            // Plunger mute: wah, wah; it sticks and nods on every beat, till it comes off with a pop
            own(
                &[
                    n(-3.5, 0.7, C(0)).by(WAH),
                    n(-2.5, 0.7, C(1)).by(WAH),
                    n(-1.25, 0.7, C(2)).by(FALLS),
                ],
                &[&[n(0.0, 0.8, C(-1)).by(&[Way::Plunger(0.2, 0.0), Way::Wobble(90.0, 11.0)])]],
            )
            .act(&[
                n(1.0, 0.3, C(0)).by(SHUT),
                n(2.0, 0.3, C(0)).by(SHUT),
                n(3.0, 0.3, C(0)).by(SHUT),
            ])
            .off(&[
                n(0.0, 0.1, C(3)).by(STOP),
                n(0.15, 0.9, C(0)).by(&[Way::Tech(Technique::Growl), Way::Plunger(0.0, 1.0)]),
            ]),
            // WA-WA: two helmets clap; wa, wa; and the head is a spring
            own(
                &[
                    n(-3.5, 0.2, C(3)).by(TIN),
                    n(-2.0, 0.45, C(2)).by(WAH),
                    n(-1.5, 0.7, C(1)).by(WAH),
                ],
                &[&[n(0.0, 1.1, C(3)).by(BOING)]],
            ),
            // DERBY HAT: tipped, politely; it flies, and swallows whom it lands on; a tiny hop under it on every beat
            own(
                &[
                    n(-3.5, 0.4, C(2)).by(&[Way::Mute(Mute::Cup)]),
                    n(-2.5, 0.4, C(1)).by(&[Way::Mute(Mute::Cup)]),
                    n(-1.5, 0.95, C(3)).by(SHAKE),
                ],
                &[&[n(0.0, 0.9, C(2)).by(&[Way::Plunger(1.0, 0.0), Way::Slide(-700.0)])]],
            )
            .act(&[
                n(1.0, 0.12, C(3)).by(TIN),
                n(2.0, 0.12, C(3)).by(TIN),
                n(2.5, 0.12, C(4)).by(TIN),
                n(3.0, 0.12, C(3)).by(TIN),
            ])
            .off(&[n(0.0, 0.15, C(-1)).by(STOP), n(0.18, 0.8, C(1)).by(DROPS)]),
            // STOP-TIME: the watch is stopped, only it ticks; four pies, and a cherry
            own(
                &[
                    n(-3.5, 0.1, C(3)).by(TIN),
                    n(-3.0, 0.1, C(2)).by(TIN),
                    n(-2.5, 0.1, C(0)).by(TIN),
                    n(-2.0, 0.1, C(2)).by(TIN),
                    n(-1.5, 0.1, C(0)).by(TIN),
                    n(-1.0, 0.1, C(3)).by(TIN),
                ],
                &[
                    &[n(0.0, 0.4, C(1)).by(SPLAT)],
                    &[n(0.0, 0.4, C(0)).by(SPLAT)],
                    &[n(0.0, 0.4, C(2)).by(SPLAT)],
                    &[n(0.0, 0.4, C(-1)).by(SPLAT)],
                ],
            )
            .stays(&[n(2.25, 0.12, C(4)).by(TIN)])
            .band(&[(-3.5, -0.5, OUT)]),
        ],
    ),
    row(
        "FLUGELHORN",
        [
            // Wingbeat: a pillow with wings: it flutters over, whump; it wakes up and flutters home
            own(
                &[
                    n(-4.0, 0.8, C(0)).by(SOFT),
                    n(-3.0, 0.4, C(1)).by(FLUTTER).db(-3.0),
                    n(-2.5, 0.4, C(2)).by(FLUTTER).db(-2.0),
                    n(-2.0, 0.4, C(1)).by(FLUTTER).db(-1.0),
                    n(-1.5, 0.4, C(2)).by(FLUTTER),
                    n(-1.0, 0.45, C(3)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.5, C(-2)).by(SIGH)]],
            )
            .stays(&[
                n(2.5, 0.22, C(1)).by(FLUTTER).db(-3.0),
                n(2.75, 0.22, C(2)).by(FLUTTER),
                n(3.0, 0.22, C(3)).by(FLUTTER),
                n(3.25, 0.5, C(4)).by(FLUTTER),
            ]),
            // FLANKING CALL: a salute, six steps on tiptoe left and right; hit from both sides; they fall on each other
            own(
                &[
                    n(-4.0, 0.45, C(3)),
                    n(-3.5, 0.2, C(0)).by(STAC).pan(-0.7),
                    n(-3.0, 0.2, C(2)).by(STAC).pan(0.7),
                    n(-2.5, 0.2, C(0)).by(STAC).pan(-0.7),
                    n(-2.0, 0.2, C(2)).by(STAC).pan(0.7),
                    n(-1.5, 0.2, C(1)).by(STAC).pan(-0.7),
                    n(-1.0, 0.2, C(3)).by(STAC).pan(0.7),
                ],
                &[
                    &[n(0.0, 0.2, C(2)).pan(-0.7), n(0.22, 0.6, C(3)).pan(-0.7)],
                    &[n(0.0, 0.2, C(1)).pan(0.7), n(0.22, 0.6, C(0)).pan(0.7)],
                ],
            )
            .stays(&[
                n(2.0, 0.3, C(0)).by(SIGH).pan(-0.4),
                n(2.5, 0.3, C(-1)).by(SIGH).pan(0.4),
                n(3.0, 0.5, C(-2)).by(SIGH),
            ]),
            // FEATHER SHOWER: shaken out; one feather floats down, and lands like a ton of stone; and is blown away
            own(
                &[
                    n(-3.5, 0.4, C(3)).by(FLUTTER).db(-2.0),
                    n(-3.0, 0.4, C(2)).by(FLUTTER).db(-2.0),
                    n(-2.5, 0.4, C(3)).by(FLUTTER).db(-2.0),
                    n(-2.0, 0.6, C(2)).by(FLUTTER).db(-3.0),
                    n(-1.25, 0.75, C(4)).by(SIGH).db(-4.0),
                ],
                &[&[n(0.0, 0.9, L(0)).by(GROWL), n(1.0, 0.4, L(0)).by(STOP)]],
            )
            .stays(&[n(2.25, 1.1, C(1)).by(&[
                Way::Tongue(Technique::Breath),
                Way::Slide(900.0),
                Way::Hairpin(0.9, 0.05),
            ])]),
            // TAKE WING: only a shadow; it drops, everybody at once; the owl turns its head: hoo, hooo
            own(
                &[n(-4.0, 3.4, C(0)).by(COMES)],
                &[&[n(0.0, 1.6, C(1)).with(&[C(-1), C(-2)])]],
            )
            .stays(&[n(2.0, 0.35, C(0)).by(SOFT), n(2.5, 0.9, C(0)).by(SAGS)])
            .band(&[(-4.0, -0.5, -5.0)]),
        ],
    ),
    row(
        "BASS TRUMPET",
        [
            // Hammer throw: whirled, faster each time round; the chain pulls taut, and winds up its own thrower
            own(
                &[
                    n(-4.0, 0.85, C(0)).by(ROARS),
                    n(-3.0, 0.6, C(1)).by(ROARS),
                    n(-2.25, 0.45, C(2)).by(ROARS),
                    n(-1.65, 0.35, C(2)).by(ROARS),
                    n(-1.0, 0.45, C(3)).by(RISES),
                ],
                &[&[n(0.0, 0.33, L(0)).by(HAULS), n(0.35, 0.3, C(3)).by(STOP)]],
            )
            .stays(&[
                n(1.0, 0.3, C(0)).by(STAC),
                n(1.5, 0.3, C(1)).by(STAC),
                n(2.0, 0.22, C(2)).by(STAC),
                n(2.33, 0.22, C(3)).by(STAC),
                n(2.67, 0.22, C(4)).by(STAC),
                n(3.0, 0.6, C(-1)).by(SPLAT),
            ]),
            // VALKYRIE RIDE: they gallop: long, short, long; then one after the other rides through
            own(
                &[
                    n(-4.0, 0.33, C(0)),
                    n(-3.67, 0.16, C(-1)).by(STAC),
                    n(-3.5, 0.45, C(0)),
                    n(-3.0, 0.33, C(1)),
                    n(-2.67, 0.16, C(0)).by(STAC),
                    n(-2.5, 0.45, C(1)),
                    n(-2.0, 0.33, C(2)),
                    n(-1.67, 0.16, C(1)).by(STAC),
                    n(-1.5, 0.95, C(2)),
                ],
                &[
                    &[n(0.0, 0.16, C(1)).by(STAC), n(0.17, 0.33, C(2))],
                    &[n(0.0, 0.16, C(1)).by(STAC), n(0.17, 0.33, C(3))],
                    &[n(0.0, 0.16, C(2)).by(STAC), n(0.17, 0.33, C(3))],
                    &[n(0.0, 0.16, C(2)).by(STAC), n(0.17, 1.2, C(4)).by(SHAKE)],
                ],
            ),
            // SHIELD CHARGE: they march up, the wall locks, it charges; the shields roll off like coins
            own(
                &[
                    n(-4.0, 0.3, L(0)).by(STAC).hard(),
                    n(-3.0, 0.3, L(0)).by(STAC).hard(),
                    n(-2.0, 0.3, L(0)).by(STAC).hard(),
                    n(-1.4, 0.3, C(3)).by(TIN).hard(),
                    n(-1.0, 0.45, C(-1)).by(ROARS),
                ],
                &[&[n(0.0, 1.0, C(0)).with(&[L(0)])]],
            )
            .stays(&[
                n(1.5, 0.9, C(3)).by(COIN).db(-2.0),
                n(2.5, 0.9, C(3)).by(COIN_FAST).db(-2.0),
            ]),
            // SPLITTING THE ANVIL: it lands, is tapped three times, and splits; three cracks go off
            own(
                &[
                    n(-3.0, 0.4, L(0)).by(STOP).hard(),
                    n(-2.0, 0.12, C(4)).by(TIN),
                    n(-1.5, 0.12, C(4)).by(TIN),
                    n(-1.0, 0.12, C(4)).by(TIN),
                ],
                &[
                    &[n(0.0, 0.12, C(4)).by(TIN), n(0.13, 0.7, L(1)).by(FLUTTER)],
                    &[n(0.0, 0.5, C(1)).by(SPLAT)],
                    &[n(0.0, 0.5, C(0)).by(SPLAT)],
                    &[n(0.0, 0.7, L(0)).by(SPLAT)],
                ],
            ),
        ],
    ),
    row(
        "MELLOPHONE",
        [
            // Slapback: hello; it cartwheels over; four slaps, softer each: its own echo
            own(
                &[
                    n(-3.5, 0.25, C(0)),
                    n(-3.25, 0.6, C(2)),
                    n(-2.5, 0.3, C(1)).by(STAC).pan(-0.5),
                    n(-2.0, 0.3, C(2)).by(STAC).pan(0.5),
                    n(-1.5, 0.3, C(3)).by(STAC).pan(-0.5),
                    n(-1.0, 0.3, C(4)).by(STAC).pan(0.5),
                ],
                &[&[n(0.0, 0.4, C(2)).with(&[C(0)])]],
            )
            .stays(&[
                n(0.5, 0.35, C(2)).by(STAC).pan(-0.7),
                n(1.0, 0.35, C(2)).by(STAC).pan(0.7).db(-5.0),
                n(1.5, 0.35, C(2)).by(STAC).pan(-0.7).db(-9.0),
            ]),
            // HORNS UP: three shirts are stuffed in, thop; thop: they are shot out one by one
            own(
                &[
                    n(-3.0, 0.2, C(0)).by(TIN),
                    n(-2.5, 0.2, C(0)).by(TIN),
                    n(-2.0, 0.2, C(0)).by(TIN),
                    n(-1.0, 0.4, C(1)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.1, L(0)).by(STOP), n(0.12, 0.35, C(0)).by(SPLAT)],
                    &[n(0.0, 0.1, L(1)).by(STOP), n(0.12, 0.35, C(1)).by(SPLAT)],
                    &[n(0.0, 0.1, L(2)).by(STOP), n(0.12, 0.8, C(2)).by(SPLAT)],
                ],
            ),
            // PRESS BOX: five photographs; and the page is printed
            own(
                &[
                    n(-4.0, 0.1, C(3)).by(TIN).pan(-0.7),
                    n(-3.0, 0.1, C(4)).by(TIN).pan(0.7),
                    n(-2.5, 0.1, C(3)).by(TIN).pan(-0.3),
                    n(-2.0, 0.1, C(4)).by(TIN).pan(0.3),
                    n(-1.5, 0.1, C(3)).by(TIN),
                    n(-1.0, 0.4, C(4)).by(FALLS),
                ],
                &[&[n(0.0, 0.17, C(1)), n(0.2, 0.9, C(3))]],
            )
            .stays(&[
                n(1.5, 0.1, C(3)).by(TIN).pan(-0.7),
                n(2.0, 0.1, C(4)).by(TIN).pan(0.7),
                n(2.25, 0.1, C(4)).by(TIN).pan(0.2),
            ]),
            // STADIUM ECHO: one lonely hand tries it, and again; then the wave goes round, everybody
            own(
                &[
                    n(-4.0, 0.7, C(0)).by(FAR).pan(-0.7),
                    n(-3.0, 0.7, C(1)).by(FAR).pan(0.0),
                    n(-1.5, 0.95, C(2)).by(COMES).pan(0.7),
                ],
                &[&[n(0.0, 0.9, C(3)).with(&[C(1), C(0)])]],
            )
            .stays(&[
                n(1.0, 0.9, C(3)).by(GOES).pan(-0.7),
                n(2.0, 0.9, C(3)).by(GOES).pan(0.0).db(-4.0),
                n(3.0, 0.7, C(3)).by(GOES).pan(0.7).db(-8.0),
            ]),
        ],
    ),
    row(
        "HORN",
        [
            // Flamethrower: a click, a cough, and then it does burn
            own(
                &[
                    n(-3.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-2.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-1.75, 0.3, C(0)).by(COUGH),
                    n(-1.0, 0.45, C(0)).by(FLUTTER),
                ],
                &[&[n(0.0, 1.0, C(0)).by(FIRE)]],
            )
            .act(&[
                n(2.0, 0.2, C(-1)).by(COUGH),
                n(2.25, 0.2, C(-1)).by(COUGH),
                n(3.0, 0.6, C(-2)).by(SIGH).db(-3.0),
            ]),
            // STOPPED HORN: a mitt is blown up in it, a breath a beat, tighter and tighter; it pops out
            own(
                &[
                    n(-4.0, 0.6, C(0)).by(STOPPED).db(-3.0),
                    n(-3.0, 0.6, C(1)).by(STOPPED).db(-2.0),
                    n(-2.0, 0.6, C(2)).by(STOPPED).db(-1.0),
                    n(-1.0, 0.45, C(3)).by(&[Way::Mute(Mute::Stopped), Way::Slide(300.0)]),
                ],
                &[&[n(0.0, 0.12, C(3)).by(STOPPED), n(0.13, 0.9, C(2)).by(DROPS)]],
            ),
            // HORN RIP: it rips through to the one, and once more, longer
            own(
                &[
                    n(-3.0, 0.3, C(-1)).by(FLUTTER),
                    n(-2.0, 0.3, C(-1)).by(FLUTTER),
                    n(-0.8, 0.12, L(0)),
                    n(-0.68, 0.12, L(2)).slur(),
                    n(-0.56, 0.12, C(0)).slur(),
                    n(-0.44, 0.12, C(1)).slur(),
                    n(-0.32, 0.12, C(2)).slur(),
                    n(-0.2, 0.18, C(3)).slur(),
                ],
                &[
                    &[n(0.0, 0.6, T(0)), n(0.62, 0.12, C(0)), n(0.75, 0.12, C(2)).slur()],
                    &[n(0.0, 1.6, T(0)).by(SHAKE)],
                ],
            ),
            // FLASHOVER: the lighter does not catch, twice; the gas goes up; a wall of fire
            own(
                &[
                    n(-4.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-3.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-2.0, 1.4, C(0)).by(&[Way::Mute(Mute::Stopped), Way::Hairpin(0.1, 1.0)]),
                ],
                &[
                    &[n(0.0, 0.9, C(1)).with(&[C(-1), C(-2)]).by(FLUTTER)],
                    &[n(0.0, 0.5, C(2)).by(FLUTTER)],
                    &[n(0.0, 0.5, C(1)).by(FLUTTER)],
                    &[n(0.0, 0.9, C(3)).by(FLUTTER)],
                ],
            )
            .stays(&[n(2.5, 0.1, C(3)).by(STOPPED_TICK), n(3.0, 0.5, C(1)).by(SIGH)]),
        ],
    ),
    row(
        "TROMBONE",
        [
            // Slide lance: hmm. A dab here, a dab there, splat; hmm; and a moustache
            own(
                &[
                    n(-4.0, 0.45, C(1)).by(SAGS),
                    n(-3.0, 0.45, C(1)).by(SAGS),
                    n(-2.0, 0.3, C(0)).by(RISES),
                    n(-1.5, 0.3, C(1)).by(FALLS),
                    n(-1.0, 0.2, C(1)).by(RISES),
                    n(-0.75, 0.2, C(2)).by(FALLS),
                ],
                &[&[n(0.0, 0.9, C(0)).by(SMEAR)]],
            )
            .act(&[
                n(1.5, 0.22, C(3)).by(RISES).pan(-0.4),
                n(1.75, 0.22, C(3)).by(FALLS).pan(0.4),
                n(2.5, 0.8, C(1)).by(&[Way::Mute(Mute::Cup), Way::Wobble(80.0, 4.0)]),
            ]),
            // SAD TROMBONE: a face is drawn, and it is not glad; wah, wah, wah, waaah
            own(
                &[
                    n(-3.0, 0.7, C(2)).by(RISES),
                    n(-2.0, 0.12, C(3)).by(POP),
                    n(-1.5, 0.12, C(3)).by(POP),
                    n(-1.0, 0.45, C(1)).by(SAGS),
                ],
                &[
                    &[n(0.0, 0.45, H(6)).by(SAD)],
                    &[n(0.0, 0.45, H(5)).by(SAD)],
                    &[n(0.0, 0.45, H(4)).by(SAD)],
                    &[n(0.0, 2.2, H(3)).by(SADDEST)],
                ],
            )
            .band(&[(0.0, 3.5, ALONE)]),
            // POWER SLIDE: a hole is dug; down it goes with a whistle; and falls out of the sky on the same place
            own(
                &[
                    n(-2.0, 0.2, L(0)).by(FLUTTER),
                    n(-1.67, 0.2, L(1)).by(FLUTTER),
                    n(-1.33, 0.2, L(0)).by(FLUTTER),
                    n(-1.0, 0.4, L(1)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.95, T(0)).by(WHISTLES)], &[n(0.0, 1.0, L(0)).by(GROWL)]],
            ),
            // PEDAL TONE: a tunnel painted on the wall; far off something whistles; and it does come out
            own(
                &[
                    n(-3.5, 0.3, C(0)).by(RISES),
                    n(-2.5, 0.2, C(1)).by(TIN),
                    n(-2.25, 0.2, C(1)).by(TIN),
                    n(-1.0, 0.45, C(2)).with(&[C(1)]).by(FAR),
                ],
                &[&[n(0.0, 1.8, L(0)).with(&[L(2), L(3)])]],
            )
            .stays(&[
                n(2.0, 0.17, L(0)).by(STAC),
                n(2.25, 0.17, L(0)).by(STAC),
                n(2.67, 0.17, L(0)).by(STAC).db(-3.0),
                n(2.92, 0.17, L(0)).by(STAC).db(-3.0),
                n(3.25, 0.5, C(2)).with(&[C(1)]).by(FAR).db(-4.0),
            ]),
        ],
    ),
    row(
        "TUBA",
        [
            // The bell: three gulps, and it tolls on whom it caught
            own(
                &[
                    n(-2.5, 0.4, C(0)).by(HAULS),
                    n(-2.0, 0.4, C(1)).by(HAULS),
                    n(-1.0, 0.45, C(2)).by(HAULS),
                ],
                &[&[n(0.0, 0.9, C(-1)).by(&[Way::Tech(Technique::Flutter), Way::Fall(-400.0)])]],
            )
            .act(&[
                n(1.0, 0.8, C(2)).by(GOES),
                n(2.0, 0.8, C(2)).by(GOES).db(-3.0),
                n(3.0, 0.7, C(2)).by(GOES).db(-6.0),
            ]),
            // OOMPAH: oom, and pah
            own(
                &[
                    n(-4.0, 0.3, L(2)).by(STAC),
                    n(-3.0, 0.3, C(2)).by(STAC).db(-3.0),
                    n(-2.0, 0.3, L(2)).by(STAC),
                    n(-1.0, 0.3, C(2)).by(STAC).db(-3.0),
                ],
                &[
                    &[n(0.0, 0.7, L(2)).by(SMEAR)],
                    &[n(0.0, 0.6, C(2)).with(&[C(1), C(0)]), n(1.0, 0.3, L(2)).by(STAC)],
                ],
            ),
            // BRASS WALL: a plate a beat is riveted on; it falls over with everything
            own(
                &[
                    n(-4.0, 0.12, C(0)).by(TIN).hard(),
                    n(-3.83, 0.12, C(0)).by(TIN),
                    n(-3.0, 0.12, C(1)).by(TIN).hard(),
                    n(-2.83, 0.12, C(1)).by(TIN),
                    n(-2.0, 0.12, C(2)).by(TIN).hard(),
                    n(-1.83, 0.12, C(2)).by(TIN),
                    n(-1.0, 0.45, C(3)).by(FALLS),
                ],
                &[&[n(0.0, 2.0, C(0)).with(&[C(-1), C(1)])]],
            ),
            // SUBSONIC: it pumps the whole page, lower a beat; and from far away a whale answers
            own(
                &[
                    n(-4.0, 0.6, C(2)).by(COMES),
                    n(-3.0, 0.6, C(1)).by(COMES),
                    n(-2.0, 0.6, C(0)).by(COMES),
                    n(-1.0, 0.45, C(-1)).by(COMES),
                ],
                &[&[n(0.0, 1.8, L(0)).with(&[L(3)]).by(GROWL)]],
            )
            .stays(&[n(2.25, 1.4, C(3)).by(&[
                Way::Mute(Mute::Cup),
                Way::Slide(-700.0),
                Way::Wobble(60.0, 4.5),
                Way::Hairpin(0.4, 0.6),
            ])]),
        ],
    ),
    row(
        "EUPHONIUM",
        [
            // Bell mortar: loaded, thump; it goes up, and it comes down; bounces, and sticks in the page
            own(
                &[
                    n(-3.0, 0.15, C(-1)).by(TIN),
                    n(-2.0, 0.2, L(0)).by(STOP).hard(),
                    n(-1.75, 0.6, C(2)).by(RISES),
                    n(-1.1, 0.6, C(3)).by(FALLS),
                ],
                &[&[n(0.0, 0.9, C(0)).with(&[C(-1)])]],
            )
            .act(&[
                n(1.0, 0.25, C(-1)).by(STAC),
                n(1.75, 0.25, C(-1)).by(STAC).db(-3.0),
                n(2.25, 0.8, C(-1)).by(QUIVERS).db(-3.0),
            ]),
            // MARCHING ORDERS: left, right, left; they walk in, and go off one by one
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(STAC),
                    n(-3.33, 0.16, C(0)).by(STAC),
                    n(-3.0, 0.3, C(2)).by(STAC),
                    n(-2.33, 0.16, C(2)).by(STAC),
                    n(-2.0, 0.3, C(0)).by(STAC),
                    n(-1.33, 0.16, C(0)).by(STAC),
                    n(-1.0, 0.3, C(2)).by(STAC),
                ],
                &[
                    &[n(0.0, 0.6, C(2)).by(SPLAT)],
                    &[n(0.0, 0.6, C(1)).by(SPLAT)],
                    &[n(0.0, 0.9, C(0)).by(SPLAT)],
                ],
            ),
            // IDENTITY CRISIS: glasses, a nose; it plays the other's part (and where it has none to copy, its own unsure)
            own(
                &[
                    n(-4.0, 0.2, C(2)).by(TIN),
                    n(-3.0, 0.5, C(1)).by(&[Way::Tech(Technique::HalfValve), Way::Slide(-150.0)]),
                    n(-1.5, 0.9, C(2)).by(&[Way::Tech(Technique::HalfValve), Way::Wobble(70.0, 4.0)]),
                ],
                &[&[n(0.0, 0.9, C(3)).by(&[Way::Scoop(-250.0), Way::Vibrato(50.0)])]],
            )
            .stays(&[n(2.0, 0.6, C(1)).by(SAGS), n(3.0, 0.2, C(-1)).by(TIN)]),
            // NOT A TUBA: it gags on it, twice; it comes up; little bangs go on; and then: pff
            own(
                &[
                    n(-3.0, 0.3, C(0)).by(COUGH),
                    n(-2.0, 0.3, C(-1)).by(COUGH),
                    n(-1.5, 0.3, C(-1)).by(COUGH),
                    n(-1.0, 0.45, C(0)).by(ROARS),
                ],
                &[&[
                    n(0.0, 0.14, C(3)).by(FLUTTER),
                    n(0.15, 0.14, C(2)).by(FLUTTER),
                    n(0.3, 0.14, C(1)).by(FLUTTER),
                    n(0.45, 0.5, L(0)).by(GROWL),
                ]],
            )
            .stays(&[
                n(1.5, 0.2, C(2)).by(SPLAT),
                n(2.5, 0.2, C(3)).by(SPLAT).db(-3.0),
                n(3.0, 0.7, C(-1)).by(SIGH).db(-3.0),
            ]),
        ],
    ),
    by_path("BARITONE HORN"),
    row(
        "SOUSAPHONE",
        [
            // Drill set: marks time, and dives; it hums along under the page; bursts out; its shako comes down after it
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.0, 0.2, C(0)).by(STAC),
                    n(-2.4, 0.4, C(2)).by(FALLS),
                    n(-2.0, 0.45, C(-1)).by(FLUTTER).db(-3.0),
                    n(-1.5, 0.45, C(0)).by(FLUTTER).db(-1.0),
                    n(-1.0, 0.45, C(1)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.17, C(-1)).by(HAULS), n(0.2, 0.8, C(0)).by(GROWL)]],
            )
            .stays(&[n(2.0, 0.8, C(3)).by(FALLS), n(3.0, 0.15, C(-1)).by(TIN)]),
            // HORN FLASH: glup, glup, glup; it coughs everything out; the last things drop out with hiccups
            own(
                &[
                    n(-3.5, 0.3, C(1)).by(SAGS),
                    n(-3.0, 0.3, C(0)).by(SAGS),
                    n(-2.5, 0.3, C(-1)).by(SAGS),
                    n(-1.5, 0.2, C(0)).by(COUGH),
                    n(-1.0, 0.2, C(1)).by(COUGH),
                    n(-0.75, 0.2, C(2)).by(COUGH),
                ],
                &[&[n(0.0, 0.8, C(2)).by(SPLAT)]],
            )
            .stays(&[
                n(1.0, 0.15, C(1)).by(TIN),
                n(1.5, 0.15, C(3)).by(TIN),
                n(2.0, 0.15, C(0)).by(TIN),
                n(2.5, 0.3, C(3)).by(RISES),
            ]),
            // DOUBLE TIME: left, right, left; then it runs, a step an eighth; kicks once, twice, and runs home
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.0, 0.2, C(-1)).by(STAC),
                    n(-2.5, 0.2, C(0)).by(STAC),
                    n(-2.0, 0.2, S(0)).by(STAC),
                    n(-1.75, 0.2, S(1)).by(STAC),
                    n(-1.5, 0.2, S(2)).by(STAC),
                    n(-1.25, 0.2, S(3)).by(STAC),
                    n(-1.0, 0.2, S(4)).by(STAC),
                    n(-0.75, 0.2, S(5)).by(STAC),
                ],
                &[&[n(0.0, 0.6, C(3)).by(SMEAR)], &[n(0.0, 0.9, C(2)).by(SMEAR)]],
            )
            .stays(&[
                n(2.5, 0.2, S(5)).by(STAC),
                n(2.75, 0.2, S(4)).by(STAC),
                n(3.0, 0.2, S(2)).by(STAC).db(-3.0),
                n(3.25, 0.2, S(1)).by(STAC).db(-6.0),
            ]),
            // COMPANY FRONT: the whole front in step; the small one trips over, gets up, and runs after them
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(STAC),
                    n(-3.0, 0.3, C(0)).by(STAC),
                    n(-2.0, 0.2, C(0)).by(STAC),
                    n(-1.5, 0.2, C(-1)).by(STAC),
                    n(-1.0, 0.2, C(0)).by(STAC),
                ],
                &[
                    &[n(0.0, 0.45, L(3)).with(&[L(0)])],
                    &[n(0.0, 0.45, L(2))],
                    &[n(0.0, 0.45, L(1))],
                    &[n(0.0, 0.9, L(0))],
                ],
            )
            .stays(&[
                n(1.75, 0.2, C(3)).by(RISES),
                n(2.0, 0.3, C(1)).by(SPLAT),
                n(2.75, 0.2, C(2)).by(STAC),
                n(3.0, 0.2, C(3)).by(STAC),
                n(3.25, 0.2, C(4)).by(STAC),
            ]),
        ],
    ),
    by_path("OPHICLEIDE"),
];
