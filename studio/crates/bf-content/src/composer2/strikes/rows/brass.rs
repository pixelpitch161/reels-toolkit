//! The brass.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{OUT, Row, n, own, row};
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
/// A cape's flap; a hoof that scrapes the ground; a wet tongue; a whirl that tightens; a moo.
const FLAPS: &[Way] = &[Way::Tongue(Technique::Breath), Way::Staccato];
const SCRAPES: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-150.0)];
const SLURPS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(400.0)];
const WHIRL: &[Way] = &[Way::Wobble(200.0, 5.0), Way::Slide(900.0), Way::Hairpin(0.4, 1.0)];
const MOO: &[Way] = &[Way::Slide(-500.0), Way::Hairpin(1.0, 0.3)];
/// It sings with nothing more to say.
const SINGS: &[Way] = &[Way::Vibrato(28.0)];
/// A moth: a wiggle; its wings, nearer, and further away; a purr; a hum that comes nearer; and what it flew into.
const WIGGLES: &[Way] = &[Way::Wobble(110.0, 9.0), Way::Hairpin(0.7, 0.3)];
const FRRR_NEARER: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(500.0),
    Way::Hairpin(0.15, 1.0),
];
const FRRR_AWAY: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(700.0),
    Way::Hairpin(0.9, 0.05),
];
const PURRS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.4, 0.1)];
const HUM_NEARER: &[Way] = &[
    Way::Mute(Mute::Cup),
    Way::Tech(Technique::Flutter),
    Way::Hairpin(0.1, 0.8),
];
const BZZT: &[Way] = &[Way::Mute(Mute::Straight), Way::Tech(Technique::Flutter), Way::Stop];
/// A head on glass, round and hollow; and the glass; and the light is gone.
const BONK: &[Way] = &[Way::Mute(Mute::Cup), Way::Stop];
const RINGS_OUT: &[Way] = &[Way::Mute(Mute::Cup), Way::Hairpin(1.0, 0.05)];
const SOFT_SAG: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(-150.0),
    Way::Hairpin(1.0, 0.2),
];
/// A herald's work: a carpet drops, rolls, lands on you, and is pulled from under you.
const THUMP: &[Way] = &[Way::Tongue(Technique::Breath), Way::Tech(Technique::HalfValve)];
const RUMBLES: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(400.0),
    Way::Hairpin(0.15, 1.0),
];
const CUP: &[Way] = &[Way::Mute(Mute::Cup)];
const YANKS: &[Way] = &[Way::Slide(1200.0), Way::Hairpin(0.6, 1.0)];
/// A sword on a shoulder, glass-clear; raised, and shaking; a cushion; a knight that snores: in, and out.
const TING: &[Way] = &[Way::Mute(Mute::Straight), Way::Hairpin(1.0, 0.05)];
const SWORD: &[Way] = &[Way::Slide(1200.0), Way::Vibrato(60.0), Way::Hairpin(0.4, 1.0)];
const PUFF: &[Way] = &[Way::Tongue(Technique::Breath), Way::Hairpin(0.8, 0.05)];
const SNORES_IN: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(300.0),
    Way::Hairpin(0.1, 0.8),
];
const SNORES_OUT: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Slide(-300.0),
    Way::Hairpin(0.8, 0.05),
];
/// Phew; and a shadow that looks for you.
const PHEW: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Slide(300.0),
    Way::Hairpin(0.8, 0.2),
];
const CREEPS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(200.0), Way::Hairpin(0.3, 1.0)];
/// A sly old snake: a jerk ("eh?"); a neck that trembles; a run over all its keys; dizzy, between two notes; a charmer's
/// tune, played by the snake; a pat; an ugly face; and that face going to a creak.
const EH: &[Way] = &[Way::Fall(-250.0)];
const TREMBLES: &[Way] = &[Way::Tech(Technique::Shake), Way::Hairpin(0.6, 0.2)];
const RUNS_UP: &[Way] = &[
    Way::Tech(Technique::HalfValve),
    Way::Slide(1500.0),
    Way::Hairpin(0.3, 1.0),
];
const DIZZY: &[Way] = &[Way::Wobble(200.0, 3.0), Way::Hairpin(1.0, 0.4)];
const TEMPTS: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Wobble(60.0, 3.0)];
const PAT: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Stop];
const UGLY: &[Way] = &[Way::Tech(Technique::Growl), Way::Stop];
const CREAKS_OUT: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(1.0, 0.05)];

pub(super) const ROWS: [Row; 12] = [
    row(
        "TRUMPET",
        [
            // Red carpet: something heavy drops; a bow, a polite little turn; a kick, and it rolls at you, nearer and
            // nearer; whump; and it is yanked from under you; bonk; and here is your medal: ting
            own(
                &[
                    n(-4.0, 0.3, L(0)).by(THUMP),
                    n(-3.0, 0.15, C(1)),
                    n(-2.84, 0.15, C(2)).slur(),
                    n(-2.68, 0.4, C(1)).slur(),
                    n(-2.0, 0.14, C(0)).by(POP).hard(),
                    n(-1.85, 1.3, L(0)).by(RUMBLES),
                ],
                &[
                    &[n(0.0, 0.45, L(0)).with(&[L(1)]).by(CUP)],
                    &[n(0.0, 0.3, C(-1)).by(SHUT)],
                ],
            )
            .stays(&[n(1.0, 0.35, C(0)).by(YANKS), n(2.5, 0.7, T(0)).by(RINGS_OUT)]),
            // KNIGHTY KNIGHT: a cushion; ting, on one shoulder; ting, on the other; the sword goes up, and up, and
            // shakes; bonk, flat on your head, wowowow; your visor falls shut; and you snore
            own(
                &[
                    n(-4.0, 0.4, C(0)).by(PUFF),
                    n(-3.0, 0.6, C(3)).by(TING),
                    n(-2.0, 0.35, C(4)).by(TING),
                    n(-1.6, 1.0, C(0)).by(SWORD),
                ],
                &[&[n(0.0, 0.14, C(3)).by(TIN), n(0.15, 0.85, C(3)).by(BOING)]],
            )
            .act(&[
                n(1.5, 0.14, C(0)).by(TIN),
                n(2.0, 0.9, L(0)).by(SNORES_IN),
                n(3.0, 0.9, L(1)).by(SNORES_OUT),
            ]),
            // GUARD OF HONOR: a carpet runs out; stamp, stamp, stamp; six trumpets go up; blat; blat; home, phew; and
            // THEN; a hat comes down on you; and one more blat, much too late
            own(
                &[
                    n(-4.0, 0.45, L(0)).by(RUMBLES).db(-4.0),
                    n(-3.5, 0.15, L(0)).by(KA).hard(),
                    n(-3.0, 0.15, L(0)).by(KA).hard(),
                    n(-2.5, 0.15, L(0)).by(KA).hard(),
                    n(-2.0, 0.15, C(2)).with(&[C(0), C(1)]).by(POP),
                ],
                &[
                    &[n(0.0, 0.25, S(0)).with(&[S(2)]).pan(-0.7)],
                    &[n(0.0, 0.25, S(1)).with(&[S(3)]).pan(0.7)],
                    &[n(0.0, 0.9, C(3)).with(&[C(0), C(1), C(2)]).by(SHAKE)],
                ],
            )
            .stays(&[
                n(1.4, 0.24, C(0)).by(PHEW),
                n(1.65, 0.28, C(1)).by(SIGH).slur(),
                n(3.1, 0.14, C(4)).by(POP).pan(-0.5),
                n(3.35, 0.35, S(0)).with(&[S(2)]),
            ])
            .band(&[(-1.7, -0.5, -20.0)]),
            // IF THE CROWN FITS: a herald, alone; it breaks off: a shadow creeps, and looks for you; CLANG: a crown as
            // big as a house; it is hammered tight: mi; re; and it fits: do
            own(
                &[
                    n(-4.0, 0.45, C(0)),
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.25, 0.2, C(1)).by(STAC),
                    n(-3.0, 0.24, C(2)),
                    n(-2.75, 0.45, L(0)).by(CREEPS),
                    n(-2.25, 0.45, H(-7)).by(CREEPS),
                    n(-1.75, 0.8, L(1)).by(CREEPS),
                ],
                &[
                    &[n(0.0, 0.9, L(0)).with(&[C(0), C(2)]).by(COIN)],
                    &[n(0.0, 0.4, S(9)).by(TIN)],
                    &[n(0.0, 0.4, S(8)).by(TIN)],
                    &[n(0.0, 0.95, C(3)).with(&[L(0), C(0), C(1), C(2)])],
                ],
            )
            .band(&[(-4.0, -2.75, ALONE), (-0.9, -0.5, OUT)]),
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
            // Lamp: click: a light; three wiggles; and it cannot help it: frrrr, nearer; bonk, a head on glass; ting;
            // and the light is gone; click; tink
            own(
                &[
                    n(-3.5, 0.12, C(3)).by(POP),
                    n(-3.36, 0.34, C(3)).by(SOFT),
                    n(-3.0, 0.4, C(0)).by(WIGGLES),
                    n(-2.5, 0.35, C(0)).by(WIGGLES),
                    n(-2.0, 0.3, C(0)).by(WIGGLES),
                    n(-1.5, 0.95, C(0)).by(FRRR_NEARER),
                ],
                &[&[n(0.0, 0.14, L(0)).by(BONK), n(0.15, 0.6, T(0)).by(RINGS_OUT)]],
            )
            .stays(&[
                n(1.0, 0.45, C(2)).by(SOFT),
                n(1.5, 0.7, C(1)).by(SOFT_SAG).slur(),
                n(2.5, 0.12, C(3)).by(POP),
                n(3.0, 0.12, T(0)).by(TIN).db(-5.0),
            ]),
            // LOOSE THREAD: three jumpers, cosy; a thread: plink; rrrip; and each comes undone, down and round; nobody
            // says a thing; and two cheeky notes
            own(
                &[
                    n(-4.0, 0.35, C(0)).with(&[C(-1)]).by(SOFT),
                    n(-3.5, 0.35, C(1)).with(&[C(0)]).by(SOFT),
                    n(-3.0, 0.7, C(2)).with(&[C(0), C(1)]).by(SOFT),
                    n(-1.5, 0.15, C(3)).by(POP),
                    n(-1.0, 0.1, S(0)).by(STAC),
                    n(-0.88, 0.1, S(1)).by(STAC),
                    n(-0.76, 0.1, S(2)).by(STAC),
                    n(-0.64, 0.1, S(3)).by(STAC),
                ],
                &[
                    &[
                        n(0.0, 0.09, C(2)).by(STAC),
                        n(0.1, 0.09, C(1)).by(STAC),
                        n(0.2, 0.25, C(3)).by(RINGS_OUT),
                    ],
                    &[
                        n(0.0, 0.09, C(3)).by(STAC),
                        n(0.1, 0.09, C(2)).by(STAC),
                        n(0.2, 0.25, C(4)).by(RINGS_OUT),
                    ],
                    &[
                        n(0.0, 0.09, C(4)).by(STAC),
                        n(0.1, 0.09, C(3)).by(STAC),
                        n(0.2, 0.6, C(5)).by(RINGS_OUT),
                    ],
                ],
            )
            .stays(&[n(2.25, 0.2, C(0)).by(STAC), n(2.5, 0.6, C(2)).by(RISES)]),
            // GLOW UP: round and round, closer and quieter; crack; and you have wings, how lovely; something hums; and
            // comes nearer: BZZT; and it went in too: bzzt
            own(
                &[
                    n(-3.5, 0.3, S(0)).by(SOFT),
                    n(-3.17, 0.3, S(1)).by(SOFT),
                    n(-2.83, 0.3, S(2)).by(SOFT),
                    n(-2.5, 0.25, S(0)).by(SOFT).db(-2.0),
                    n(-2.23, 0.25, S(1)).by(SOFT).db(-2.0),
                    n(-1.96, 0.25, S(2)).by(SOFT).db(-2.0),
                    n(-1.7, 0.2, S(0)).by(SOFT).db(-4.0),
                    n(-1.48, 0.2, S(1)).by(SOFT).db(-4.0),
                    n(-1.26, 0.3, S(2)).by(SOFT).db(-4.0),
                    n(-0.7, 0.12, C(3)).by(POP).hard(),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(0)),
                        n(0.13, 0.12, C(1)),
                        n(0.26, 0.12, C(2)),
                        n(0.39, 0.5, C(3)).by(SHAKE),
                    ],
                    &[n(0.0, 0.8, L(0)).by(BZZT)],
                ],
            )
            .stays(&[n(1.05, 0.8, L(0)).by(HUM_NEARER), n(3.0, 0.35, T(0)).by(BZZT).db(-3.0)]),
            // BIG LAMP: it has seen it; frrrr, up and away, further and further; a shadow; tonk, a small one, high up;
            // and below, a wing as big as the page, on everyone; click: dark; and it has its lamp, and purrs
            own(
                &[
                    n(-4.0, 0.9, C(3)).by(SOFT),
                    n(-3.0, 1.4, C(0)).by(FRRR_AWAY),
                    n(-1.55, 0.5, L(0)).by(COMES),
                    n(-1.0, 0.14, T(0)).by(TIN),
                ],
                &[
                    &[n(0.0, 0.1, T(0)).with(&[L(0)]).by(TIN), n(0.1, 0.35, L(0)).by(SOFT)],
                    &[n(0.0, 0.1, T(1)).with(&[L(0)]).by(TIN), n(0.1, 0.35, L(1)).by(SOFT)],
                    &[n(0.0, 0.1, T(0)).with(&[L(0)]).by(TIN), n(0.1, 0.35, L(0)).by(SOFT)],
                    &[n(0.0, 0.1, T(1)).with(&[L(0)]).by(TIN), n(0.1, 0.7, L(0)).by(SOFT)],
                ],
            )
            .stays(&[
                n(2.1, 0.12, C(2)).by(POP),
                n(2.3, 0.9, C(3)).by(SOFT),
                n(3.25, 0.5, C(0)).by(PURRS),
            ])
            .band(&[(2.1, 3.7, -14.0)]),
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
    row(
        "BARITONE HORN",
        [
            // Ole!: a flap of the cape, and one; it scrapes the ground, longer, and longer; it gallops; and hits the
            // door behind the cape; its own two horns come off, clonk, clonk
            own(
                &[
                    n(-4.0, 0.15, C(0)).by(FLAPS),
                    n(-3.5, 0.15, C(1)).by(FLAPS),
                    n(-3.0, 0.15, C(2)).by(FLAPS),
                    n(-2.5, 0.2, L(0)).by(SCRAPES),
                    n(-2.0, 0.3, L(0)).by(SCRAPES),
                    n(-1.5, 0.45, L(0)).by(SCRAPES),
                    n(-1.0, 0.12, L(0)).by(STOP),
                    n(-0.83, 0.12, L(1)).by(STOP),
                    n(-0.67, 0.12, L(2)).by(STOP),
                ],
                &[&[n(0.0, 0.15, C(3)).with(&[L(0)]).by(TIN), n(0.16, 0.9, L(0)).by(QUIVERS)]],
            )
            .stays(&[
                n(1.25, 0.2, C(1)).by(TIN).pan(-0.6),
                n(1.75, 0.2, C(0)).by(TIN).pan(0.6),
            ]),
            // POINT TAKEN: ring the bull: a ring spins on a finger, faster; and flies; ting, on the left horn; it likes
            // that; ting, it caught the next one with the right; it hops for joy; and the third one is a truck's tyre;
            // again! again!
            own(
                &[
                    n(-4.0, 0.2, C(1)).by(FLAPS),
                    n(-3.0, 0.9, C(2)).by(COIN),
                    n(-2.0, 0.9, C(2)).by(COIN_FAST),
                    n(-1.0, 0.45, C(1)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.12, C(2)).by(TIN), n(0.13, 0.6, C(2)).by(QUIVERS)],
                    &[n(0.0, 0.12, C(3)).by(TIN), n(0.13, 0.6, C(3)).by(QUIVERS)],
                    &[n(0.0, 0.7, L(0)).with(&[L(2)]).by(SOFT)],
                ],
            )
            .stays(&[n(3.0, 0.2, C(2)).by(STAC), n(3.5, 0.3, C(3)).by(STAC)]),
            // LOVE AT FIRST SIGHT: soft hooves, one, two, three, four, five; it stands; and licks you; it turns round,
            // and wiggles; and sits down on you: moo
            own(
                &[
                    n(-3.5, 0.25, L(0)).by(SOFT),
                    n(-3.0, 0.25, L(2)).by(SOFT),
                    n(-2.5, 0.25, L(0)).by(SOFT),
                    n(-2.0, 0.25, L(2)).by(SOFT),
                    n(-1.5, 0.25, L(0)).by(SOFT),
                ],
                &[&[n(0.0, 0.6, C(0)).by(SLURPS)]],
            )
            .act(&[
                n(1.2, 0.2, L(0)).by(SOFT),
                n(1.5, 0.2, L(0)).by(SOFT),
                n(2.0, 0.35, L(2)).by(WAH),
                n(2.5, 0.35, L(1)).by(WAH),
                n(3.0, 0.35, L(2)).by(WAH),
                n(3.5, 0.35, L(1)).by(WAH),
            ])
            .off(&[n(0.0, 0.3, L(0)).by(SOFT).hard(), n(0.35, 1.4, L(2)).by(MOO)]),
            // THE ROSE: the cape grows, a flap a beat, each deeper; it whirls shut; and nothing, only the little bell in
            // it, clonk, clonk; and it opens: there is the note it always left out; it shuts, and spits you out
            own(
                &[
                    n(-4.0, 0.3, C(2)).by(FLAPS),
                    n(-3.0, 0.4, C(0)).by(FLAPS),
                    n(-2.0, 0.2, L(0)).by(FLAPS),
                    n(-1.75, 0.6, C(0)).by(WHIRL),
                    n(-0.95, 0.12, C(3)).by(TIN).db(-6.0),
                    n(-0.72, 0.12, C(3)).by(TIN).db(-6.0),
                ],
                &[&[n(0.0, 1.9, C(0)).with(&[L(0), C(1), C(2)]).by(SINGS)]],
            )
            .stays(&[
                n(2.6, 0.25, C(0)).by(SHUT),
                n(2.95, 0.15, C(2)).by(POP).hard(),
                n(3.6, 0.2, L(0)).by(STAC),
            ])
            .band(&[(-1.1, -0.5, OUT)]),
        ],
    ),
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
    row(
        "OPHICLEIDE",
        [
            // Whiplash: a rattle on its tail; eh?; EH?; it hangs there trembling; all eleven keys; crack; dizzy, to and
            // fro; clack, back together; and a stiff little walk home
            own(
                &[
                    n(-4.0, 0.1, C(0)).by(CLICK),
                    n(-3.87, 0.1, C(1)).by(CLICK),
                    n(-3.74, 0.1, C(0)).by(CLICK),
                    n(-3.61, 0.1, C(1)).by(CLICK),
                    n(-3.48, 0.1, C(0)).by(CLICK),
                    n(-3.0, 0.25, C(1)).by(EH),
                    n(-2.0, 0.45, C(2)).by(EH),
                    n(-1.5, 0.5, C(2)).by(TREMBLES).db(-4.0),
                    n(-0.95, 0.42, C(-1)).by(RUNS_UP),
                ],
                &[&[n(0.0, 0.1, C(3)).with(&[C(0)]).by(KA)]],
            )
            .act(&[
                n(0.6, 0.6, C(1)).by(DIZZY),
                n(1.3, 0.12, C(-1)).by(CLICK),
                n(1.75, 0.15, C(0)).by(STAC).db(-2.0),
                n(2.25, 0.15, C(1)).by(STAC).db(-3.0),
                n(2.75, 0.15, C(0)).by(STAC).db(-4.0),
                n(3.25, 0.15, C(1)).by(STAC).db(-5.0),
            ]),
            // FORBIDDEN FRUIT: a tree rustles up; three soft, sweet notes: have one; chomp; a cloud; and THUNDER; a fig
            // leaf rocks down, and down, and down; pat; and two lazy claps of its keys: it was never there
            own(
                &[
                    n(-4.0, 0.12, S(0)).by(STAC),
                    n(-3.87, 0.12, S(2)).by(STAC),
                    n(-3.74, 0.12, S(4)).by(STAC),
                    n(-3.61, 0.12, S(6)).by(STAC),
                    n(-3.48, 0.2, S(7)).by(STAC),
                    n(-3.0, 0.45, C(0)).by(TEMPTS),
                    n(-2.5, 0.45, S(3)).by(TEMPTS).slur(),
                    n(-2.0, 0.8, C(1)).by(TEMPTS).slur(),
                    n(-1.0, 0.2, C(-1)).by(SPLAT).hard(),
                    n(-0.7, 0.18, L(0)).by(SOFT).db(-8.0),
                ],
                &[&[n(0.0, 1.0, L(0)).with(&[L(2), L(3)]).by(FLUTTER)]],
            )
            .act(&[
                n(1.1, 0.35, C(2)).by(SAGS),
                n(1.5, 0.35, C(1)).by(SAGS).db(-1.0),
                n(1.9, 0.35, C(0)).by(SAGS).db(-2.0),
                n(2.35, 0.12, C(-1)).by(PAT).db(-3.0),
                n(2.8, 0.12, C(1)).by(CLICK),
                n(3.1, 0.12, C(0)).by(CLICK),
            ]),
            // SNAKE: a telephone; beep, beep; a square, a square; faster; chomp; it runs round and round after you,
            // higher every round; and bites itself, as it always ends
            own(
                &[
                    n(-4.0, 0.15, L(0)).by(KA),
                    n(-3.5, 0.15, C(0)).by(STOP),
                    n(-3.25, 0.15, C(2)).by(STOP),
                    n(-3.0, 0.15, S(0)).by(STOP),
                    n(-2.5, 0.15, S(1)).by(STOP),
                    n(-2.0, 0.12, S(2)).by(STOP),
                    n(-1.75, 0.12, S(3)).by(STOP),
                    n(-1.5, 0.12, S(4)).by(STOP),
                    n(-1.25, 0.12, S(5)).by(STOP),
                    n(-1.0, 0.12, S(6)).by(STOP),
                    n(-0.75, 0.12, S(7)).by(STOP),
                ],
                &[&[
                    n(0.0, 0.14, C(0)).with(&[C(-3)]).by(STOP),
                    n(0.2, 0.14, C(0)).with(&[C(-3)]).by(STOP),
                ]],
            )
            .act(&[
                n(1.0, 0.12, S(0)).by(STOP),
                n(1.25, 0.12, S(2)).by(STOP),
                n(1.5, 0.12, S(4)).by(STOP),
                n(1.75, 0.12, S(2)).by(STOP),
                n(2.0, 0.12, S(1)).by(STOP),
                n(2.2, 0.12, S(3)).by(STOP),
                n(2.4, 0.12, S(5)).by(STOP),
                n(2.6, 0.12, S(3)).by(STOP),
                n(2.8, 0.12, S(2)).by(STOP),
                n(2.97, 0.12, S(4)).by(STOP),
                n(3.14, 0.12, S(6)).by(STOP),
                n(3.31, 0.12, S(7)).by(STOP),
            ])
            .off(&[
                n(0.0, 0.2, S(4)).with(&[S(0)]).by(STOP),
                n(0.25, 0.2, S(2)).by(STOP),
                n(0.5, 0.35, S(0)).by(SAGS),
                n(1.0, 0.25, C(3)).by(POP),
            ]),
            // BAD HAIR DAY: a beauty parlour, a slow chord; two slices of cucumber: pop, pop; pat, pat on the eyes; and
            // they open: the ugliest chord it has, short on everybody, each higher; a mirror: ting; her own chord; and
            // she crumbles; and it eats the slice
            own(
                &[
                    n(-4.0, 0.9, C(0)).with(&[C(1), C(2)]).by(SOFT),
                    n(-3.0, 0.45, C(1)).with(&[C(2), C(3)]).by(SOFT),
                    n(-2.5, 0.15, S(6)).by(POP),
                    n(-1.5, 0.15, S(7)).by(POP),
                    n(-1.0, 0.14, C(-1)).by(PAT),
                    n(-0.8, 0.14, C(-1)).by(PAT),
                ],
                &[
                    &[n(0.0, 0.48, C(0)).with(&[H(1), H(6), H(13)]).by(FLUTTER)],
                    &[n(0.0, 0.4, H(2)).with(&[H(3), H(8), H(15)]).by(UGLY)],
                    &[n(0.0, 0.4, H(4)).with(&[H(5), H(10)]).by(UGLY)],
                    &[n(0.0, 0.6, H(6)).with(&[H(7), H(12)]).by(UGLY)],
                ],
            )
            .stays(&[
                n(2.1, 0.12, T(0)).by(STOP),
                n(2.3, 0.7, C(0)).with(&[H(1), H(6)]).by(CREAKS_OUT).db(-2.0),
                n(3.1, 0.12, L(2)).by(CLICK),
                n(3.25, 0.12, L(1)).by(CLICK).db(-1.0),
                n(3.42, 0.12, L(0)).by(CLICK).db(-2.0),
                n(3.75, 0.15, C(0)).by(KA),
            ]),
        ],
    ),
];
