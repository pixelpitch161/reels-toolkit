//! The brass.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{N, OUT, Row, n, own, row};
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
/// A plunger over a drain: it pumps, up and down; it strains; and what comes out is glad to be out.
const PUMPS: &[Way] = &[Way::Plunger(0.0, 1.0), Way::Wobble(120.0, 3.0)];
const STRAINS: &[Way] = &[
    Way::Plunger(0.1, 0.3),
    Way::Tech(Technique::Growl),
    Way::Slide(500.0),
    Way::Hairpin(0.3, 1.0),
];
const PLOPS: &[Way] = &[Way::Mute(Mute::Cup), Way::Fall(-900.0), Way::Staccato];
/// Cloth: a helmet of it on your ears; a waiter's smile; a mouse trap.
const CLOTH: &[Way] = &[
    Way::Mute(Mute::Cup),
    Way::Tongue(Technique::Breath),
    Way::Hairpin(1.0, 0.2),
];
const POLITE: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(200.0), Way::Hairpin(0.3, 0.9)];
const RIB: &[Way] = &[
    Way::Mute(Mute::Straight),
    Way::Wobble(120.0, 16.0),
    Way::Hairpin(1.0, 0.1),
];
const ASKS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(200.0), Way::Staccato];
/// Iron on iron, that rings; flat iron that does not; and red-hot iron on glass, and in water.
const CLANG: &[Way] = &[Way::Mute(Mute::Straight), Way::Hairpin(1.0, 0.1)];
const KRANG: &[Way] = &[
    Way::Mute(Mute::Straight),
    Way::Tech(Technique::Flutter),
    Way::Hairpin(1.0, 0.1),
];
const HISSES: &[Way] = &[
    Way::Mute(Mute::Practice),
    Way::Tech(Technique::Flutter),
    Way::Slide(-300.0),
    Way::Hairpin(1.0, 0.05),
];
/// Lips on a mouthpiece: a kiss, sucked in, and its smack; and a flutter after it.
const KISS: &[Way] = &[
    Way::Tech(Technique::HalfValve),
    Way::Slide(900.0),
    Way::Hairpin(0.2, 1.0),
];
const SHY: &[Way] = &[Way::Mute(Mute::Cup), Way::Wobble(150.0, 1.2), Way::Hairpin(0.4, 0.6)];
/// Half stopped: a throw across a whole stadium, up and down again; what falls like a leaf; mustard.
const THROWS: &[Way] = &[Way::Mute(Mute::Practice), Way::Slide(1000.0), Way::Hairpin(0.4, 1.0)];
const COMES_DOWN: &[Way] = &[Way::Mute(Mute::Practice), Way::Slide(-800.0), Way::Hairpin(0.9, 0.4)];
const LEAF: &[Way] = &[Way::Slide(-700.0), Way::Wobble(120.0, 3.0), Way::Hairpin(0.9, 0.2)];
const SQUIRTS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Slide(700.0), Way::Hairpin(0.4, 1.0)];
const HUM_GROWS: &[Way] = &[Way::Mute(Mute::Stopped), Way::Hairpin(0.1, 1.0)];
/// Fire: a match's fuse, a rip from the bottom to the top, what crackles on; foam; a spring, and what a grill says.
const FUSE: &[Way] = &[
    Way::Mute(Mute::Stopped),
    Way::Tech(Technique::Flutter),
    Way::Hairpin(0.1, 0.6),
];
const RIPS: &[Way] = &[Way::Slide(1700.0), Way::Hairpin(0.4, 1.0)];
const CRACKLES: &[Way] = &[
    Way::Mute(Mute::Stopped),
    Way::Tech(Technique::Flutter),
    Way::Hairpin(1.0, 0.03),
];
const SPRINGS_UP: &[Way] = &[Way::Slide(900.0), Way::Staccato];
/// A slide that puts itself straight.
const RUNS_BACK: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(700.0),
    Way::Hairpin(0.9, 0.3),
];
const WHISTLES_DOWN: &[Way] = &[Way::Mute(Mute::Straight), Way::Slide(-1100.0), Way::Hairpin(0.6, 1.0)];
const CREAKS: &[Way] = &[
    Way::Tech(Technique::HalfValve),
    Way::Tech(Technique::Growl),
    Way::Slide(150.0),
];
/// The plunger on your face; and off it; and the hat that swallows you.
const STICKS: &[Way] = &[Way::Plunger(0.2, 0.0), Way::Wobble(90.0, 11.0)];
const GWAH: &[Way] = &[Way::Tech(Technique::Growl), Way::Plunger(0.0, 1.0)];
const SWALLOWS: &[Way] = &[Way::Plunger(1.0, 0.0), Way::Slide(-700.0)];
/// A horse says what it thinks of it; a mitt that gets tight; gas, before there is a flame.
const NEIGHS: &[Way] = &[Way::Tech(Technique::Shake), Way::Fall(-300.0)];
const STRETCHES: &[Way] = &[Way::Mute(Mute::Stopped), Way::Slide(300.0)];
const GAS: &[Way] = &[Way::Mute(Mute::Stopped), Way::Hairpin(0.1, 1.0)];
/// A bell that hums on in your head; a belly on the water; and the water, coming back.
const BEATS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.9, 0.3)];
const WIDE_FLAT: &[Way] = &[Way::Tech(Technique::Growl), Way::Fall(-300.0), Way::Hairpin(1.0, 0.3)];
const WATER: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(-400.0),
    Way::Hairpin(0.7, 0.05),
];
/// Silk; a balloon let go; a top that runs out; a jet of water; a whirr that runs down.
const SILK: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Slide(-500.0),
    Way::Hairpin(0.7, 0.1),
];
const WHIZZES: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(1500.0),
    Way::Wobble(200.0, 5.0),
    Way::Hairpin(1.0, 0.05),
];
const SPINS_OUT: &[Way] = &[Way::Wobble(45.0, 3.0), Way::Slide(-300.0), Way::Hairpin(0.9, 0.2)];
const JET: &[Way] = &[Way::Tech(Technique::Flutter), Way::Wobble(150.0, 1.8)];
const WHIRRS: &[Way] = &[
    Way::Tech(Technique::Flutter),
    Way::Slide(-700.0),
    Way::Hairpin(1.0, 0.2),
];
/// Something hums behind a lid that is not quite shut.
const HUM_THIN: &[Way] = &[Way::Mute(Mute::Straight), Way::Hairpin(0.1, 0.8)];
/// What the endings of the ordinary attack of the BASS TRUMPET share.
const BASS_TRUMPET_WIND: &[N] = &[
    n(-4.0, 0.85, C(0)).by(ROARS),
    n(-3.0, 0.6, C(1)).by(ROARS),
    n(-2.0, 0.45, C(2)).by(ROARS),
    n(-1.5, 0.35, C(2)).by(ROARS),
    n(-1.0, 0.45, C(3)).by(RISES),
];
/// What the endings of the ordinary attack of the MELLOPHONE share.
const MELLOPHONE_WIND: &[N] = &[
    n(-3.5, 0.25, C(0)).by(STAC),
    n(-3.0, 0.25, C(1)).by(STAC),
    n(-2.5, 0.7, C(1)).by(RISES),
    n(-1.5, 0.2, C(1)).by(BONK),
    n(-1.0, 0.2, C(2)).by(BONK),
];
/// What the endings of the ordinary attack of the TROMBONE share.
const TROMBONE_WIND: &[N] = &[
    n(-3.5, 0.4, C(1)).by(SAGS),
    n(-3.0, 0.4, C(1)).by(SAGS),
    n(-2.0, 0.3, C(0)).by(RISES),
    n(-1.5, 0.3, C(1)).by(FALLS),
    n(-1.0, 0.2, C(1)).by(RISES),
    n(-0.75, 0.2, C(2)).by(FALLS),
];
/// What the endings of the ordinary attack of the TUBA share.
const TUBA_WIND: &[N] = &[
    n(-4.0, 0.4, C(0)).by(HAULS).db(-4.0),
    n(-3.5, 0.4, C(1)).by(HAULS).db(-2.0),
    n(-3.0, 0.45, C(2)).by(HAULS),
    n(-2.5, 1.9, C(1)).by(COMES).db(-3.0),
];
/// What the endings of the ordinary attack of the EUPHONIUM share.
const EUPHONIUM_WIND: &[N] = &[
    n(-3.0, 0.15, C(-1)).by(TIN),
    n(-2.0, 0.2, L(0)).by(STOP).hard(),
    n(-1.75, 0.6, C(2)).by(RISES),
    n(-1.1, 0.6, C(3)).by(FALLS),
];
/// A jelly: something runs right into it; it wobbles; and spits it out.
const BLOOP: &[Way] = &[Way::Mute(Mute::Cup), Way::Fall(-900.0)];
const WOBBLES: &[Way] = &[Way::Mute(Mute::Cup), Way::Wobble(220.0, 3.0), Way::Hairpin(1.0, 0.2)];
const SPITS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(1000.0), Way::Hairpin(1.0, 0.4)];
/// What the endings of the ordinary attack of the BARITONE HORN share.
const BARITONE_HORN_WIND: &[N] = &[
    n(-4.0, 0.15, C(0)).by(FLAPS),
    n(-3.5, 0.15, C(1)).by(FLAPS),
    n(-3.0, 0.15, C(2)).by(FLAPS),
    n(-2.5, 0.2, L(0)).by(SCRAPES),
    n(-2.0, 0.3, L(0)).by(SCRAPES),
    n(-1.5, 0.45, L(0)).by(SCRAPES),
    n(-1.0, 0.12, L(0)).by(STOP),
    n(-0.83, 0.12, L(1)).by(STOP),
    n(-0.67, 0.12, L(2)).by(STOP),
];
/// A bottle: a glug; it goes up, whistling; and what a gong says.
const GLUGS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(-300.0), Way::Staccato];
const WHISTLES_UP: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(900.0), Way::Hairpin(0.4, 1.0)];
const GONG: &[Way] = &[Way::Vibrato(25.0), Way::Hairpin(1.0, 0.15)];
/// What the endings of the ordinary attack of the CORNET share.
const CORNET_WIND: &[N] = &[
    n(-3.5, 0.7, C(0)).by(WAH),
    n(-2.5, 0.7, C(1)).by(WAH),
    n(-1.25, 0.7, C(2)).by(FALLS),
];
/// A shirt that comes open in the air.
const UNFOLDS: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(500.0),
    Way::Hairpin(1.0, 0.1),
];

pub(super) const ROWS: [Row; 12] = [
    row(
        "TRUMPET",
        [
            // Red carpet: something heavy drops; a bow, a polite little turn; a kick, and it rolls at you, nearer and nearer; whump;
            // and it is yanked from under you; bump; and here is your medal: ting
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
            .stays(&[
                n(0.5, 0.35, C(0)).by(YANKS),
                n(1.0, 0.2, L(0)).by(THUMP).db(-3.0),
                n(2.5, 0.7, T(0)).by(RINGS_OUT),
            ]),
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
                    n(-1.75, 0.7, L(1)).by(CREEPS),
                    n(-1.0, 0.12, L(0)).by(STOP).db(-3.0),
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
    )
    .again(&[
        // champagne: a glove shakes the bottle: glug; glug; glug; glug; it flies, whistling; POP, and all the fizz there is; plop, the
        // cork, on your head; hic; and here is your medal: ting; hic
        own(
            &[
                n(-4.0, 0.2, C(0)).by(GLUGS),
                n(-3.5, 0.2, C(1)).by(GLUGS),
                n(-3.0, 0.2, C(2)).by(GLUGS),
                n(-2.5, 0.2, C(3)).by(GLUGS),
                n(-2.0, 1.4, C(1)).by(WHISTLES_UP),
            ],
            &[
                &[
                    n(0.0, 0.1, C(3)).with(&[C(1)]).by(TIN),
                    n(0.12, 1.1, T(1)).by(KRANG).db(-4.0),
                ],
                &[n(0.0, 0.3, C(0)).by(SHUT)],
            ],
        )
        .stays(&[
            n(1.5, 0.2, C(-1)).by(PLOPS),
            n(2.0, 0.15, C(1)).by(SPRINGS_UP),
            n(2.5, 0.45, T(0)).by(RINGS_OUT),
            n(3.0, 0.15, C(2)).by(SPRINGS_UP),
        ]),
        // a medal, far too big, whirled round and round like a hammer, and let go; GONG; thud, it lies on you; you heave; it rolls off,
        // round, and round; here is a small one: ting
        own(
            &[
                n(-4.0, 0.85, C(0)).by(THROWS),
                n(-3.0, 0.58, C(1)).by(THROWS),
                n(-2.38, 0.33, C(2)).by(THROWS),
                n(-2.0, 1.4, C(3)).by(WHISTLES_DOWN),
            ],
            &[
                &[n(0.0, 1.2, L(0)).with(&[L(1), L(2)]).by(GONG)],
                &[n(0.0, 0.4, L(1)).by(CLANG)],
            ],
        )
        .stays(&[
            n(1.5, 0.18, L(0)).by(THUMP).hard(),
            n(1.72, 0.3, C(0)).by(STRAINS).db(-2.0),
            n(2.06, 0.4, C(3)).by(COIN),
            n(2.5, 0.42, T(0)).by(RINGS_OUT),
            n(2.95, 0.5, C(2)).by(COIN_FAST).db(-3.0),
        ]),
    ]),
    row(
        "CORNET",
        [
            // it blows under the plunger, one tone higher each time, and that hits where nobody looked for it: thwock. It is on: pull,
            // plop, off; and then it walks away like an octopus, arm after arm, and pulls itself off with a pop
            own(CORNET_WIND, &[&[n(0.0, 0.45, C(-1)).by(STICKS)]])
                .act(&[
                    n(0.5, 0.42, C(0)).by(PUMPS),
                    n(1.0, 0.3, L(0)).by(PLOPS).db(2.0),
                    n(1.5, 0.3, C(0)).by(SHUT).db(-1.0),
                    n(2.0, 0.3, C(0)).by(SHUT).db(-1.0),
                    n(3.0, 0.3, C(0)).by(SHUT).db(-2.0),
                    n(3.4, 0.5, C(1)).by(STRAINS).db(-2.0),
                ])
                .off(&[n(0.0, 0.1, C(3)).by(STOP), n(0.15, 0.9, C(0)).by(GWAH)]),
            // WA-WA: wa; shut, a dry clap; wa; and one long polite note that waits, please, step in; FWUMP, all cloth, and up it goes;
            // flop, a rib rattles; down; and nothing; two tiny questions; a breath; SNAP, like a mouse trap; hop, hop, hop
            own(
                &[
                    n(-4.0, 0.45, C(2)).by(WAH),
                    n(-3.5, 0.15, C(3)).by(SHUT).hard(),
                    n(-3.0, 0.45, C(2)).by(WAH),
                    n(-2.0, 0.95, C(1)).by(POLITE),
                    n(-1.0, 0.4, C(1)).by(SOFT).slur(),
                ],
                &[&[n(0.0, 0.25, L(0)).by(CLOTH), n(0.27, 0.4, C(0)).by(RISES)]],
            )
            .stays(&[
                n(0.56, 0.18, C(3)).by(PLOPS),
                n(0.76, 0.3, C(4)).by(RIB).db(-3.0),
                n(1.0, 0.25, L(0)).by(THUMP),
                n(2.0, 0.2, C(2)).by(ASKS).db(-3.0),
                n(2.5, 0.2, C(3)).by(ASKS).db(-3.0),
                n(3.5, 0.4, C(0)).by(SIGH).db(-2.0),
            ])
            .off(&[
                n(0.0, 0.1, C(4)).by(TIN),
                n(0.5, 0.15, C(0)).by(STAC),
                n(1.0, 0.15, C(1)).by(STAC),
                n(1.5, 0.15, C(2)).by(STAC),
            ])
            .band(&[(1.9, 3.4, -9.0)]),
            // the straight mute goes in like a cup and is shaken; the bowler comes down over the enemy, and four more hats on it,
            // each a step higher. Then the mallet goes up; bonk, and back down the whole ladder at once
            own(
                &[
                    n(-3.5, 0.4, C(2)).by(CUP),
                    n(-2.5, 0.4, C(1)).by(CUP),
                    n(-1.5, 0.95, C(3)).by(SHAKE),
                ],
                &[&[n(0.0, 0.7, C(2)).by(SWALLOWS)]],
            )
            .act(&[
                n(1.0, 0.15, S(0)).by(TIN),
                n(1.5, 0.15, S(1)).by(TIN),
                n(2.0, 0.15, S(2)).by(TIN),
                n(2.5, 0.15, S(3)).by(TIN),
                n(2.7, 0.9, C(1)).by(RISES).db(-3.0),
            ])
            .alone(&[
                n(1.0, 0.5, C(1)).by(RISES),
                n(1.5, 0.2, L(2)).by(BONK).db(1.0),
                n(2.0, 0.2, C(2)).by(ASKS).db(-3.0),
                n(2.5, 0.2, C(3)).by(ASKS).db(-3.0),
            ])
            .off(&[
                n(0.0, 0.15, C(-1)).by(BONK).db(2.0),
                n(0.15, 0.1, S(3)).by(TIN),
                n(0.25, 0.1, S(2)).by(TIN),
                n(0.35, 0.1, S(1)).by(TIN),
                n(0.45, 0.1, S(0)).by(TIN),
                n(0.6, 0.5, C(1)).by(DROPS),
            ]),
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
    )
    .again(&[
        // a whole set of them: five thwocks up the enemy, each higher than the one before; then they are knocked on like doors,
        // and all five pop off as one
        own(
            CORNET_WIND,
            &[&[
                n(0.0, 0.2, C(-1)).by(STICKS),
                n(0.25, 0.2, S(-2)).by(STICKS),
                n(0.5, 0.2, S(-1)).by(STICKS),
                n(0.75, 0.2, S(0)).by(STICKS),
                n(1.0, 0.35, S(1)).by(STICKS),
            ]],
        )
        .act(&[
            n(1.5, 0.15, C(3)).by(TIN),
            n(2.0, 0.15, C(2)).by(TIN),
            n(2.5, 0.15, C(3)).by(TIN),
            n(3.0, 0.15, C(2)).by(TIN),
        ])
        .off(&[
            n(0.0, 0.1, C(3)).with(&[C(1), C(2), C(4)]).by(STOP),
            n(0.15, 0.9, C(0)).by(GWAH),
        ]),
        // the handle first: it stands on the enemy and swings, tick, tock, tick, tock, until it falls over
        own(
            &[
                n(-3.5, 0.7, C(0)).by(WAH),
                n(-2.5, 0.42, C(1)).by(WAH),
                n(-2.0, 0.85, C(2)).by(FALLS),
                n(-1.0, 0.12, C(3)).by(TIN).db(-3.0),
            ],
            &[&[n(0.0, 0.5, C(-1)).by(STICKS)]],
        )
        .act(&[
            n(0.62, 0.14, C(3)).by(TIN),
            n(1.0, 0.12, C(4)).by(TIN),
            n(2.0, 0.12, C(2)).by(TIN),
            n(3.0, 0.12, C(4)).by(TIN),
        ])
        .off(&[n(0.0, 0.1, C(3)).by(STOP), n(0.3, 0.3, L(0)).by(THUMP)]),
    ]),
    row(
        "FLUGELHORN",
        [
            // Lamp, and a moth: click: a light; three wiggles; and it cannot help it: frrrr, nearer; bonk, a head on glass; ting; and
            // the light is gone; click; tink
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
                    n(-1.26, 0.22, S(2)).by(SOFT).db(-4.0),
                    n(-1.0, 0.12, C(2)).by(SOFT).db(-3.0),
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
    )
    .again(&[
        // the second time it is a candle: slap, face first in the wax; and round it goes, and round, higher, it cannot stop; one
        // breath: pff, out; and nothing; and two low notes with soot on their faces
        own(
            &[
                n(-3.5, 0.12, C(3)).by(POP),
                n(-3.36, 0.34, C(3)).by(SOFT),
                n(-3.0, 0.4, C(0)).by(WIGGLES),
                n(-2.5, 0.35, C(0)).by(WIGGLES),
                n(-2.0, 0.3, C(0)).by(WIGGLES),
                n(-1.5, 0.95, C(0)).by(FRRR_NEARER),
            ],
            &[&[n(0.0, 0.2, L(0)).with(&[C(0)]).by(SPLAT)]],
        )
        .act(&[
            n(0.5, 0.48, C(1)).by(WIGGLES),
            n(1.0, 0.48, C(2)).by(WIGGLES),
            n(1.5, 0.46, C(3)).by(WIGGLES),
            n(2.2, 0.3, C(0)).by(PUFF),
            n(2.95, 0.35, L(1)).by(SOFT).db(-2.0),
            n(3.4, 0.5, L(0)).by(SOFT_SAG).db(-2.0),
        ]),
        // the third time it is a paper lantern: bump; and there they all come, and sit down in a row, one, two, three ... nine;
        // click: dark; and off they go, all at once
        own(
            &[
                n(-3.5, 0.12, C(3)).by(POP),
                n(-3.36, 0.34, C(3)).by(SOFT),
                n(-3.0, 0.4, C(0)).by(WIGGLES),
                n(-2.5, 0.35, C(0)).by(WIGGLES),
                n(-2.0, 0.3, C(0)).by(WIGGLES),
                n(-1.5, 0.95, C(0)).by(FRRR_NEARER),
            ],
            &[&[n(0.0, 0.14, C(0)).with(&[L(0)]).by(CLOTH), n(0.25, 0.1, S(0)).by(STAC)]],
        )
        .stays(&[
            n(0.5, 0.1, S(1)).by(STAC).db(-2.0),
            n(0.75, 0.1, S(2)).by(STAC).db(-2.0),
            n(1.0, 0.1, S(3)).by(STAC).db(-2.0),
            n(1.25, 0.1, S(4)).by(STAC).db(-2.0),
            n(1.5, 0.1, S(5)).by(STAC).db(-2.0),
            n(1.75, 0.1, S(6)).by(STAC).db(-2.0),
            n(2.0, 0.1, S(7)).by(STAC).db(-2.0),
            n(2.25, 0.1, S(8)).by(STAC).db(-2.0),
            n(2.5, 0.1, C(3)).by(POP),
            n(3.0, 0.6, C(3)).by(FRRR_AWAY).db(-1.0),
        ]),
    ]),
    row(
        "BASS TRUMPET",
        [
            // Hammer throw, by what is on the chain. The red-hot sword: whirled, faster each time round; the chain pulls taut, and
            // winds up its own thrower
            own(
                BASS_TRUMPET_WIND,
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
            // VALKYRIE RIDE: the call, once for every rider, a fifth higher each; and they gallop; the lance, bright and hard; two
            // hooves on your head; and off they go, over the edge
            own(
                &[
                    n(-3.5, 0.16, C(0)),
                    n(-3.33, 0.3, C(1)).by(NEIGHS),
                    n(-3.0, 0.16, C(2)),
                    n(-2.83, 0.3, C(3)).by(NEIGHS),
                    n(-2.5, 0.16, C(4)),
                    n(-2.33, 0.9, C(5)).by(NEIGHS),
                    n(-1.0, 0.16, C(0)).by(STAC),
                    n(-0.83, 0.08, C(0)).by(STAC),
                    n(-0.75, 0.24, C(2)).by(STAC),
                ],
                &[
                    &[n(0.0, 0.45, C(3)).with(&[C(1)]).by(CLANG)],
                    &[n(0.0, 0.1, L(0)).with(&[L(1)]).by(STOP)],
                    &[n(0.0, 0.1, L(1)).with(&[L(2)]).by(STOP)],
                    &[n(0.0, 0.1, L(0)).with(&[L(1)]).by(STOP)],
                ],
            )
            .stays(&[
                n(2.25, 0.16, C(2)).by(STAC),
                n(2.42, 0.08, C(2)).by(STAC),
                n(2.5, 0.2, C(3)).by(STAC),
                n(2.75, 0.16, C(2)).by(STAC).db(-3.0),
                n(2.92, 0.08, C(2)).by(STAC).db(-3.0),
                n(3.0, 0.2, C(3)).by(STAC).db(-4.0),
                n(3.25, 0.16, C(2)).by(STAC).db(-7.0),
                n(3.42, 0.08, C(2)).by(STAC).db(-8.0),
                n(3.5, 0.2, C(3)).by(STAC).db(-9.0),
            ]),
            // SHIELD CHARGE: a shield, a shield, a shield: clang, clang, clang; they lock: KRANG; small quick feet behind the wall; it charges;
            // the shields fall flat, one after the other; and there somebody stands without; and runs
            own(
                &[
                    n(-4.0, 0.3, C(-1)).by(KRANG).hard(),
                    n(-3.5, 0.3, C(0)).by(KRANG).hard(),
                    n(-3.0, 0.3, C(1)).by(KRANG).hard(),
                    n(-1.5, 0.4, C(3)).with(&[C(1)]).by(KRANG).hard(),
                    n(-1.0, 0.08, C(0)).by(STAC).db(-3.0),
                    n(-0.88, 0.08, C(1)).by(STAC).db(-3.0),
                    n(-0.76, 0.08, C(0)).by(STAC).db(-2.0),
                    n(-0.64, 0.08, C(1)).by(STAC).db(-1.0),
                ],
                &[&[n(0.0, 0.7, L(0)).with(&[L(2)]).by(GROWL)]],
            )
            .stays(&[
                n(0.45, 0.12, T(2)).by(CLANG),
                n(0.58, 0.12, T(3)).by(CLANG),
                n(0.71, 0.5, T(4)).by(CLANG),
                n(2.35, 0.1, S(4)).by(STAC).db(-3.0),
                n(2.47, 0.1, S(5)).by(STAC).db(-3.0),
                n(2.59, 0.1, S(4)).by(STAC).db(-3.0),
                n(2.71, 0.1, S(6)).by(STAC).db(-4.0),
                n(2.83, 0.1, S(5)).by(STAC).db(-4.0),
                n(2.95, 0.1, S(7)).by(STAC).db(-5.0),
                n(3.15, 0.6, T(0)).by(COIN_FAST).db(-5.0),
            ]),
            // SPLITTING THE ANVIL: it lands, deep iron; the sword goes up, and up; KLANG; and out of it, wet and thick, comes one of
            // each of you; plop, back they fall; a long hiss, it sets; and the shells come off: tink, tink, tink
            own(
                &[
                    n(-3.0, 0.5, L(0)).by(STOP).hard(),
                    n(-2.0, 0.35, S(0)).by(ROARS),
                    n(-1.65, 0.35, S(2)).by(ROARS).slur(),
                    n(-1.3, 0.35, S(4)).by(ROARS).slur(),
                    n(-0.95, 0.25, S(6)).by(ROARS).slur(),
                    n(-0.65, 0.14, T(0)).by(TIN).hard(),
                ],
                &[
                    &[n(0.0, 0.6, L(1)).with(&[L(2)]).by(SPLAT)],
                    &[n(0.0, 0.5, L(2)).by(SPLAT)],
                    &[n(0.0, 0.5, L(1)).by(SPLAT)],
                    &[n(0.0, 0.6, L(0)).by(SPLAT)],
                ],
            )
            .stays(&[
                n(2.05, 0.25, C(-1)).by(PLOPS),
                n(2.3, 0.9, C(2)).by(HISSES),
                n(3.0, 0.12, T(1)).by(TIN),
                n(3.25, 0.12, T(0)).by(TIN).db(-2.0),
                n(3.5, 0.12, T(2)).by(TIN).db(-3.0),
            ]),
        ],
    )
    .again(&[
        // a horseshoe: CLANG, a ringer, and it rings on; the chain snaps taut; steam; and it goes round its own thrower like a
        // hoop that drops, quicker and lower; clank
        own(BASS_TRUMPET_WIND, &[&[n(0.0, 0.75, T(1)).by(CLANG)]]).stays(&[
            n(0.5, 1.4, C(2)).by(HISSES),
            n(2.0, 0.3, T(0)).by(CLANG),
            n(2.3, 0.3, T(1)).by(CLANG),
            n(2.55, 0.25, T(2)).by(CLANG),
            n(2.75, 0.2, T(3)).by(CLANG),
            n(2.92, 0.2, T(4)).by(CLANG),
            n(3.07, 0.18, T(5)).by(CLANG),
            n(3.4, 0.2, L(0)).by(TIN).hard(),
        ]),
        // a ham on a string: it is whirled, and flaps; a soft wet slap, no iron in it at all; the string goes round you, flap, flap,
        // flap; and then you eat: a small bite, and a small bite, eight of them, lower and lower: you are getting fat
        own(
            &[
                n(-4.0, 0.2, C(0)).by(FLAPS).db(-3.0),
                n(-3.5, 0.2, C(1)).by(FLAPS).db(-3.0),
                n(-3.0, 0.2, C(0)).by(FLAPS).db(-2.0),
                n(-2.5, 0.2, C(1)).by(FLAPS).db(-2.0),
                n(-2.0, 0.2, C(1)).by(FLAPS).db(-1.0),
                n(-1.5, 0.2, C(2)).by(FLAPS),
                n(-1.0, 0.2, C(2)).by(FLAPS),
                n(-0.75, 0.2, C(3)).by(FLAPS),
            ],
            &[&[
                n(0.0, 0.2, C(-1)).with(&[L(0)]).by(SPLAT),
                n(0.22, 0.1, C(2)).by(FLAPS),
                n(0.36, 0.1, C(1)).by(FLAPS),
                n(0.5, 0.1, C(0)).by(FLAPS),
            ]],
        )
        .stays(&[
            n(1.5, 0.12, S(7)).by(STAC).db(-1.0),
            n(1.75, 0.12, S(6)).by(STAC).db(-1.0),
            n(2.0, 0.12, S(5)).by(STAC).db(-1.0),
            n(2.25, 0.12, S(4)).by(STAC).db(-1.0),
            n(2.5, 0.12, S(3)).by(STAC).db(-1.0),
            n(2.75, 0.12, S(2)).by(STAC).db(-1.0),
            n(3.0, 0.12, S(1)).by(STAC).db(-1.0),
            n(3.25, 0.2, S(0)).by(STAC),
        ]),
    ]),
    row(
        "MELLOPHONE",
        [
            // Stadium snacks, by what comes flying: a hop, a hop, a throw, two soft bounces, the second higher. A hot dog: fump, the
            // bun shuts on you; the mustard squirts, over to your neighbour: splat; plop, you are out
            own(MELLOPHONE_WIND, &[&[n(0.0, 0.4, L(2)).with(&[C(0)]).by(CLOTH)]]).stays(&[
                n(0.5, 0.45, C(1)).by(SQUIRTS),
                n(1.0, 0.3, C(3)).by(SPLAT),
                n(2.0, 0.25, C(0)).by(SPRINGS_UP),
            ]),
            // HORNS UP: three slats; a shirt out of the cannon, and it comes open as it flies: splat, a shirt too big; the next; splat;
            // the next; it is hoisted, and flaps
            own(
                &[
                    n(-3.0, 0.2, C(0)).by(TIN),
                    n(-2.5, 0.2, C(0)).by(TIN),
                    n(-2.0, 0.2, C(0)).by(TIN),
                    n(-1.0, 0.2, C(1)).by(RISES),
                    n(-0.77, 0.24, C(2)).by(UNFOLDS).db(-2.0),
                ],
                &[
                    &[
                        n(0.0, 0.1, L(0)).by(STOP),
                        n(0.12, 0.35, C(0)).by(SPLAT),
                        n(0.5, 0.28, C(3)).by(UNFOLDS).db(-5.0),
                    ],
                    &[
                        n(0.0, 0.1, L(1)).by(STOP),
                        n(0.12, 0.35, C(1)).by(SPLAT),
                        n(0.5, 0.28, C(4)).by(UNFOLDS).db(-5.0),
                    ],
                    &[n(0.0, 0.1, L(2)).by(STOP), n(0.12, 0.8, C(2)).by(SPLAT)],
                ],
            )
            .act(&[
                n(2.85, 0.15, C(2)).by(SHAKE),
                n(3.02, 0.15, C(1)).by(PLOPS),
                n(3.25, 0.15, C(0)).by(PLOPS),
                n(3.5, 0.2, C(-1)).by(PLOPS),
            ])
            .alone(&[n(2.2, 0.9, C(3)).by(LEAF), n(3.2, 0.2, C(-1)).by(PLOPS).db(-3.0)]),
            // KISS CAM: clank, a camera; it finds you; lips; nearer; and mwah on every one of you, sucked in, with a smack; and then it
            // does not know where to look
            own(
                &[
                    n(-4.0, 0.3, T(2)).by(TIN).hard(),
                    n(-3.5, 0.9, C(1)).by(SHY),
                    n(-2.0, 0.3, C(1)).by(KISS),
                    n(-1.5, 0.4, C(2)).by(KISS),
                ],
                &[
                    &[n(0.0, 0.14, C(2)).by(KISS), n(0.16, 0.12, T(1)).by(POP)],
                    &[n(0.0, 0.14, C(1)).by(KISS), n(0.16, 0.12, T(0)).by(POP)],
                    &[n(0.0, 0.14, C(0)).by(KISS), n(0.16, 0.12, T(2)).by(POP)],
                ],
            )
            .stays(&[
                n(1.3, 0.9, C(1)).by(SHY),
                n(2.3, 0.9, C(2)).by(SHY).db(-2.0),
                n(3.3, 0.4, C(1)).by(SAGS).db(-3.0),
            ]),
            // STADIUM ECHO: the floodlights go on, clunk, clunk, clunk, clunk, each lower, and they hum; a throw, up, up, and down; a
            // pat in a glove; and nothing; and then they are all on you, one by one, a step higher each; nothing; and off they go
            own(
                &[
                    n(-4.0, 0.14, C(3)).by(TIN).hard(),
                    n(-3.85, 0.3, C(0)).by(HUM_GROWS).db(-9.0),
                    n(-3.5, 0.14, C(2)).by(TIN).hard(),
                    n(-3.35, 0.3, C(0)).by(HUM_GROWS).db(-6.0),
                    n(-3.0, 0.14, C(1)).by(TIN).hard(),
                    n(-2.85, 0.3, C(0)).by(HUM_GROWS).db(-3.0),
                    n(-2.5, 0.14, C(0)).by(TIN).hard(),
                    n(-2.0, 0.5, C(0)).by(THROWS),
                    n(-1.48, 0.45, C(3)).by(COMES_DOWN).slur(),
                    n(-1.0, 0.1, C(0)).by(PAT),
                ],
                &[
                    &[n(0.0, 0.45, L(0)).with(&[L(1)]).by(GROWL)],
                    &[n(0.0, 0.3, S(0)).with(&[L(0)]).by(STOP)],
                    &[n(0.0, 0.3, S(1)).with(&[L(0)]).by(STOP)],
                    &[n(0.0, 0.3, S(2)).with(&[L(0)]).by(STOP)],
                ],
            )
            .stays(&[
                n(2.5, 0.12, C(0)).by(STAC),
                n(2.67, 0.07, C(0)).by(STAC),
                n(2.75, 0.2, C(1)).by(STAC),
                n(3.0, 0.12, C(0)).by(STAC).db(-3.0),
                n(3.17, 0.07, C(0)).by(STAC).db(-3.0),
                n(3.25, 0.2, C(1)).by(STAC).db(-4.0),
                n(3.5, 0.12, C(0)).by(STAC).db(-7.0),
                n(3.67, 0.07, C(0)).by(STAC).db(-8.0),
            ])
            .band(&[(-0.9, -0.5, OUT), (1.6, 2.4, OUT)]),
        ],
    )
    .again(&[
        // an ice cream: plop, and on top, ting, the cherry; it slides off you; plop, on your neighbour; and crack, the wafer
        own(MELLOPHONE_WIND, &[&[n(0.0, 0.3, L(1)).with(&[T(0)]).by(PLOPS)]]).stays(&[
            n(0.5, 0.45, C(3)).by(WHISTLES_DOWN),
            n(1.0, 0.25, L(0)).by(PLOPS).db(1.0),
            n(2.0, 0.1, T(1)).by(TIN),
            n(2.12, 0.1, T(3)).by(TIN),
        ]),
        // popcorn: bonk, a bucket; pop; POP, on your neighbour's head; pop; and the bucket flies off: POP
        own(MELLOPHONE_WIND, &[&[n(0.0, 0.35, C(0)).with(&[L(0)]).by(STOPPED)]]).stays(&[
            n(0.5, 0.1, T(2)).by(POP),
            n(1.0, 0.15, C(2)).with(&[T(1)]).by(POP).db(1.0),
            n(1.25, 0.1, T(3)).by(POP).db(-2.0),
            n(1.5, 0.1, T(1)).by(POP),
            n(2.0, 0.2, T(0)).with(&[C(3)]).by(POP).db(2.0),
        ]),
    ]),
    row(
        "HORN",
        [
            // CHILI, AND A FIREWORKS SMOKER: two pods bitten off, tick, tick, the cough that is held back, the cheeks fill; fire.
            // Then it coughs twice and breathes out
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
                n(3.0, 0.5, C(-2)).by(SIGH).db(-3.0),
            ]),
            // STOPPED HORN: a mitt is blown up in it, a breath a beat, tighter and tighter; smack; and it steams, longer than one
            // thinks; flick, the print of it off your face
            own(
                &[
                    n(-4.0, 0.6, C(0)).by(STOPPED).db(-3.0),
                    n(-3.0, 0.6, C(1)).by(STOPPED).db(-2.0),
                    n(-2.0, 0.6, C(2)).by(STOPPED).db(-1.0),
                    n(-1.0, 0.45, C(3)).by(STRETCHES),
                ],
                &[&[n(0.0, 0.12, C(3)).by(STOPPED), n(0.13, 0.7, C(2)).by(DROPS)]],
            )
            .act(&[n(1.0, 1.9, C(2)).by(HISSES).db(-2.0), n(3.0, 0.12, C(3)).by(SPLAT)]),
            // HORN RIP: a bottle clinks; the fuse; it clinks again; and up it goes, right through you, up, and up; BANG, and two more,
            // smaller and higher; and nothing but crackle; tock, there stands the stick; plock, and there you sit on it
            own(
                &[
                    n(-3.5, 0.14, T(1)).by(CLANG),
                    n(-3.0, 0.48, C(0)).by(FUSE),
                    n(-2.5, 0.9, C(1)).by(FUSE),
                    n(-1.5, 0.14, T(1)).by(CLANG),
                    n(-1.0, 0.98, L(0)).by(RIPS),
                ],
                &[
                    &[
                        n(0.0, 0.18, L(2)).with(&[L(0)]).by(STOP),
                        n(0.2, 0.78, C(1)).by(RIPS).slur(),
                    ],
                    &[
                        n(0.0, 0.3, T(0)).with(&[C(0)]).by(FIRE),
                        n(0.4, 0.25, T(1)).with(&[C(1)]).by(FIRE).db(-4.0),
                        n(0.75, 0.22, T(2)).with(&[C(2)]).by(FIRE).db(-7.0),
                        n(0.98, 0.8, C(3)).by(CRACKLES),
                    ],
                ],
            )
            .stays(&[n(3.0, 0.12, C(0)).by(STOP), n(3.5, 0.25, C(1)).by(PLOPS)]),
            // FLASHOVER: the lighter does not catch, twice; the gas goes up; a wall of fire; and you are toast: plop, plop, plop, the
            // butter; it melts
            own(
                &[
                    n(-4.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-3.0, 0.1, C(3)).by(STOPPED_TICK),
                    n(-2.0, 1.4, C(0)).by(GAS),
                ],
                &[
                    &[n(0.0, 0.9, C(1)).with(&[C(-1), C(-2)]).by(FLUTTER)],
                    &[n(0.0, 0.5, C(2)).by(FLUTTER)],
                    &[n(0.0, 0.5, C(1)).by(FLUTTER)],
                    &[n(0.0, 0.9, C(3)).by(FLUTTER)],
                ],
            )
            .act(&[
                n(2.0, 0.2, C(1)).by(PLOPS),
                n(2.5, 0.2, C(0)).by(PLOPS),
                n(3.0, 0.2, C(-1)).by(PLOPS),
                n(3.2, 0.7, C(1)).by(CRACKLES).db(-4.0),
            ]),
        ],
    )
    .again(&[
        // the second time it is one match: a short puff, and then only a fuse that hisses and goes nowhere; the band waits; splat
        own(
            &[
                n(-3.0, 0.1, C(3)).by(STOPPED_TICK),
                n(-2.0, 0.1, C(3)).with(&[L(1)]).by(STOPPED_TICK),
                n(-1.75, 0.3, C(0)).by(COUGH),
                n(-1.0, 0.45, C(0)).by(FLUTTER),
            ],
            &[&[n(0.0, 0.24, C(0)).by(FIRE), n(0.25, 1.2, C(3)).by(HISSES)]],
        )
        .act(&[n(3.0, 0.15, C(1)).by(SPLAT)])
        .band(&[(1.5, 2.5, -12.0)]),
        // the third time it holds up a lighter: click; it crackles, the lid springs, down it goes, and hisses in the puddle
        own(
            &[
                n(-3.0, 0.1, C(3)).by(STOPPED_TICK),
                n(-2.0, 0.1, C(3)).with(&[C(0)]).by(STOPPED_TICK),
                n(-1.75, 0.2, C(0)).by(COUGH),
                n(-1.5, 0.1, C(1)).by(STOPPED_TICK),
                n(-1.0, 0.45, C(0)).by(FLUTTER),
            ],
            &[&[n(0.0, 1.2, C(0)).by(CRACKLES)]],
        )
        .act(&[
            n(1.35, 0.3, C(1)).by(SPRINGS_UP),
            n(1.68, 0.3, C(3)).by(FALLS).slur(),
            n(2.0, 0.3, C(1)).by(HISSES),
        ]),
    ]),
    row(
        "TROMBONE",
        [
            // Slide lance, a painter: hmm; a dab here, a dab there; splat, a wet stroke right across your face; and what was missing: a
            // dab, and a dab, a moustache; and a top hat, plop, from above. With you gone it paints you from memory, with wings: ting, a
            // halo; and up you go
            own(
                TROMBONE_WIND,
                &[&[
                    n(0.0, 0.1, C(0)).with(&[L(0)]).by(SPLAT),
                    n(0.12, 0.35, C(-1)).by(RUNS_BACK),
                ]],
            )
            .act(&[
                n(0.75, 0.2, C(1)).by(SPLAT),
                n(1.0, 0.25, C(3)).by(SPLAT),
                n(1.5, 0.25, C(0)).by(PLOPS).db(1.0),
            ])
            .alone(&[
                n(0.45, 0.5, C(0)).by(SLURPS),
                n(2.05, 0.1, C(2)).by(STAC),
                n(2.17, 0.1, C(1)).by(STAC),
                n(2.4, 0.1, T(1)).by(TIN),
                n(2.6, 1.2, C(1)).by(YANKS).db(-5.0),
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
            // LOOK DOWN: a hole is dug; down it goes with a whistle; and falls out of the sky on the same place
            own(
                &[
                    n(-2.0, 0.2, L(0)).by(FLUTTER),
                    n(-1.67, 0.2, L(1)).by(FLUTTER),
                    n(-1.33, 0.2, L(0)).by(FLUTTER),
                    n(-1.0, 0.4, L(1)).by(FLUTTER),
                ],
                &[&[n(0.0, 0.95, T(0)).by(WHISTLES)], &[n(0.0, 1.0, L(0)).by(GROWL)]],
            ),
            // JUST PAINT: a tunnel painted on the wall; far off something whistles; and it does come out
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
    )
    .again(&[
        // ... a gold frame: clack, it hangs crooked; tap, straight; it creaks, and is crooked again; tap; and down it comes
        own(
            TROMBONE_WIND,
            &[&[
                n(0.0, 0.1, C(0)).with(&[L(0)]).by(SPLAT),
                n(0.12, 0.35, C(-1)).by(RUNS_BACK),
            ]],
        )
        .act(&[
            n(1.0, 0.2, L(1)).by(STOP).db(1.0).hard(),
            n(1.5, 0.1, T(1)).by(TIN),
            n(2.0, 0.44, C(1)).by(CREAKS),
            n(2.5, 0.1, T(1)).by(TIN),
            n(3.0, 0.4, C(2)).by(FALLS),
        ])
        .alone(&[
            n(0.45, 0.5, C(0)).by(SLURPS),
            n(2.05, 0.1, C(2)).by(STAC),
            n(2.17, 0.1, C(1)).by(STAC),
            n(2.4, 0.1, T(1)).by(TIN),
            n(2.6, 1.2, C(1)).by(YANKS).db(-5.0),
        ]),
        // ... two eyes: a dab, pop; a dab, plop, and one is much too big; they look at each other; blink; and blink, blink
        own(
            TROMBONE_WIND,
            &[&[
                n(0.0, 0.1, C(0)).with(&[L(0)]).by(SPLAT),
                n(0.12, 0.35, C(-1)).by(RUNS_BACK),
            ]],
        )
        .act(&[
            n(0.75, 0.15, C(3)).by(POP),
            n(1.0, 0.3, C(-1)).by(PLOPS).db(1.0),
            n(1.4, 0.1, T(1)).by(TIN).db(-3.0),
            n(2.4, 0.1, T(1)).by(TIN).db(-3.0),
            n(2.6, 0.1, T(1)).by(TIN).db(-3.0),
            n(3.2, 0.1, T(1)).by(TIN).db(-3.0),
        ])
        .alone(&[
            n(0.45, 0.5, C(0)).by(SLURPS),
            n(2.05, 0.1, C(2)).by(STAC),
            n(2.17, 0.1, C(1)).by(STAC),
            n(2.4, 0.1, T(1)).by(TIN),
            n(2.6, 1.2, C(1)).by(YANKS).db(-5.0),
        ]),
    ]),
    row(
        "TUBA",
        [
            // The bell: three breaths in, bigger and bigger; BONG, and once more by itself; and it hums on in your head, and beats
            own(
                TUBA_WIND,
                &[&[n(0.0, 0.22, L(3)).with(&[L(0)]).by(STOP), n(0.25, 0.7, L(3)).by(GOES)]],
            )
            .act(&[
                n(0.7, 0.28, C(0)).by(BEATS).db(-2.0),
                n(1.0, 0.9, C(0)).by(BEATS),
                n(2.0, 0.9, C(0)).by(BEATS).db(-2.0),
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
            // BRASS WALL: a castle goes up, a wall a clang; the chain runs out, faster and faster; and the drawbridge is down, on you;
            // thud, you again; creak, creak, up it goes; CLANG, the gate; and it is home
            own(
                &[
                    n(-3.5, 0.3, C(0)).by(TIN).hard(),
                    n(-3.0, 0.3, C(1)).by(TIN).hard(),
                    n(-2.5, 0.3, C(2)).by(TIN).hard(),
                    n(-2.0, 0.3, C(3)).by(TIN).hard(),
                    n(-1.5, 0.1, C(0)).by(TIN),
                    n(-1.25, 0.1, C(0)).by(TIN),
                    n(-1.05, 0.1, C(0)).by(TIN),
                    n(-0.9, 0.08, C(0)).by(TIN),
                    n(-0.78, 0.08, C(0)).by(TIN),
                    n(-0.68, 0.08, C(0)).by(TIN),
                    n(-0.6, 0.08, C(0)).by(TIN),
                ],
                &[&[n(0.0, 0.9, L(0)).with(&[L(2), L(3)]).by(GROWL)]],
            )
            .stays(&[
                n(1.0, 0.2, L(2)).by(STOP),
                n(1.5, 0.2, C(1)).by(CREAKS),
                n(1.72, 0.5, C(1)).by(FALLS),
                n(2.5, 0.4, T(3)).with(&[C(0)]).by(CLANG).hard(),
                n(3.5, 0.25, L(1)).by(SOFT).db(-2.0),
            ]),
            // SUBSONIC: a diving board: dwoing; dwoinng; dwoinnng, lower and lower; and nothing; and a belly flop, wide, and as low as
            // it goes; the water runs back; and somebody down there blows bubbles
            own(
                &[
                    n(-3.0, 0.45, C(2)).by(BOING),
                    n(-2.0, 0.7, C(1)).by(BOING),
                    n(-1.0, 0.48, C(0)).by(BOING),
                ],
                &[&[n(0.0, 0.1, L(2)).by(STOP), n(0.11, 1.5, L(0)).by(WIDE_FLAT)]],
            )
            .stays(&[
                n(1.65, 0.3, C(1)).by(WATER),
                n(2.0, 0.15, C(0)).by(SPRINGS_UP),
                n(2.4, 0.15, C(1)).by(SPRINGS_UP).db(-1.0),
                n(2.75, 0.15, C(2)).by(SPRINGS_UP).db(-2.0),
                n(3.05, 0.15, C(3)).by(SPRINGS_UP).db(-3.0),
                n(3.3, 0.15, C(4)).by(SPRINGS_UP).db(-4.0),
            ])
            .band(&[(-0.5, -0.05, OUT)]),
        ],
    )
    .again(&[
        // ... a soap bubble: gulp, gulp, gulp of air; blip, it closes round you, so softly; and you float, wobbling, up; pop; and that
        // was the bell, as low as it goes: DONG
        own(
            &[
                n(-4.0, 0.4, C(0)).by(HAULS).db(-4.0),
                n(-3.5, 0.4, C(1)).by(HAULS).db(-2.0),
                n(-3.0, 0.45, C(2)).by(HAULS),
                n(-2.5, 0.1, T(0)).by(POP).db(2.0),
            ],
            &[&[
                n(0.0, 0.1, T(1)).by(POP),
                n(0.12, 0.7, C(1)).by(WHIRL).db(-3.0),
                n(0.86, 0.1, T(0)).by(POP),
            ]],
        )
        .stays(&[
            n(1.0, 0.22, L(0)).with(&[L(2)]).by(STOP).db(3.0),
            n(1.25, 1.2, L(0)).by(GOES),
        ])
        .band(&[(-2.3, -0.5, OUT), (0.0, 0.95, -12.0)])
        .under(-6.0),
        // the clapper falls out of it: tink tink; and it swings on, and does not ring: tup; tup
        own(
            TUBA_WIND,
            &[&[n(0.0, 0.22, L(3)).with(&[L(0)]).by(STOP), n(0.25, 0.6, L(3)).by(GOES)]],
        )
        .act(&[
            n(1.0, 0.1, T(0)).with(&[T(1)]).by(TIN),
            n(1.2, 0.1, T(2)).by(TIN).db(-3.0),
            n(2.0, 0.15, L(1)).by(PAT),
            n(3.0, 0.15, L(1)).by(PAT).db(-2.0),
        ]),
    ]),
    row(
        "EUPHONIUM",
        [
            // Human cannonball: loaded, thump; it goes up, and it comes down; and sticks, head first: poc; and a little flag
            own(EUPHONIUM_WIND, &[&[n(0.0, 0.9, C(0)).with(&[C(-1)])]]).act(&[
                n(1.5, 0.7, C(-1)).by(QUIVERS),
                n(2.5, 0.15, C(1)).by(STAC).db(-3.0),
                n(2.75, 0.15, C(2)).by(STAC).db(-3.0),
                n(3.0, 0.15, C(1)).by(STAC).db(-4.0),
                n(3.25, 0.15, C(2)).by(STAC).db(-5.0),
            ]),
            // MARCHING ORDERS: left; right; left; each takes a bow, and goes off; the third the fattest; and floats down on silk
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(STAC),
                    n(-3.0, 0.3, C(2)).by(STAC),
                    n(-2.0, 0.3, C(0)).by(STAC),
                    n(-1.33, 0.16, C(0)).by(STAC),
                    n(-1.0, 0.3, C(2)).by(STAC),
                ],
                &[
                    &[
                        n(0.0, 0.07, C(2)),
                        n(0.08, 0.07, C(1)),
                        n(0.16, 0.3, C(2)).with(&[C(0)]).by(SPLAT),
                        n(0.5, 0.45, C(3)).by(SILK).db(-6.0),
                    ],
                    &[
                        n(0.0, 0.07, C(1)),
                        n(0.08, 0.07, C(0)),
                        n(0.16, 0.3, C(1)).with(&[C(-1)]).by(SPLAT),
                        n(0.5, 0.45, C(2)).by(SILK).db(-6.0),
                    ],
                    &[
                        n(0.0, 0.07, C(0)),
                        n(0.08, 0.07, C(-1)),
                        n(0.16, 0.5, L(0)).with(&[L(1), L(2)]).by(SPLAT),
                        n(0.7, 0.7, C(1)).by(SILK).db(-6.0),
                    ],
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
            // NOT A TUBA: a balloon is blown up: fff; squeak; squeak-squeak; no no no; a poodle, and it walks, on tiptoe; POP; it
            // sniffs at what is left; and its own knot opens: round and round, up, and gone
            own(
                &[
                    n(-4.0, 0.45, C(-1)).by(COMES),
                    n(-3.5, 0.2, T(3)).by(KISS),
                    n(-3.0, 0.14, L(2)).by(STAC).hard(),
                    n(-2.83, 0.14, L(2)).by(STAC).hard(),
                    n(-2.66, 0.14, L(2)).by(STAC).hard(),
                    n(-2.5, 0.12, T(2)).by(KISS),
                    n(-2.35, 0.12, T(1)).by(KISS),
                    n(-2.0, 0.1, S(7)).by(STAC),
                    n(-1.5, 0.1, S(8)).by(STAC),
                    n(-1.0, 0.1, S(7)).by(STAC),
                    n(-0.75, 0.1, S(8)).by(STAC),
                ],
                &[
                    &[n(0.0, 0.16, T(1)).with(&[C(0), L(0)]).by(POP)],
                    &[n(0.0, 0.16, T(2)).with(&[C(1)]).by(POP)],
                    &[n(0.0, 0.16, T(1)).with(&[C(0)]).by(POP)],
                ],
            )
            .stays(&[
                n(1.85, 0.14, T(1)).by(KISS).db(-4.0),
                n(2.02, 0.14, T(1)).by(KISS).db(-4.0),
                n(2.5, 1.2, C(2)).by(WHIZZES),
            ]),
        ],
    )
    .again(&[
        // ... its helmet and its cape are yours now: BOP; ta-taa; and off you fly, and round, and up; there you swim; you look
        // down: oh; THUMP; and now your parachute opens: pop; oh well
        own(
            EUPHONIUM_WIND,
            &[&[
                n(0.0, 0.12, C(0)).with(&[C(-1)]).by(STOP),
                n(0.2, 0.08, C(2)).by(STAC),
                n(0.32, 0.14, C(3)).with(&[C(1)]).by(STAC).hard(),
            ]],
        )
        .act(&[
            n(0.52, 0.98, C(0)).by(RUNS_UP),
            n(1.6, 0.22, C(4)).by(QUIVERS).db(-2.0),
            n(1.86, 0.22, C(4)).by(WHISTLES_DOWN),
            n(2.1, 0.2, L(0)).by(THUMP).db(2.0),
            n(2.36, 0.12, C(2)).by(POP).db(-2.0),
            n(2.6, 0.6, C(2)).by(SAD).db(-4.0),
        ])
        .alone(&[
            n(0.9, 0.2, L(0)).by(THUMP).db(1.0),
            n(1.35, 0.12, C(2)).by(POP).db(-2.0),
            n(1.7, 0.6, C(2)).by(SAD).db(-4.0),
        ]),
        // ... a birthday cake: it flies over to a merry little tune; SPLAT; a blob for you, and a blob for you; and the cherry: plop
        own(
            &[
                n(-3.0, 0.15, C(-1)).by(TIN),
                n(-2.0, 0.2, L(0)).by(STOP),
                n(-1.75, 0.2, C(0)).by(STAC),
                n(-1.5, 0.2, C(1)).by(STAC),
                n(-1.25, 0.2, C(2)).by(STAC),
                n(-1.0, 0.2, C(1)).by(STAC),
                n(-0.75, 0.2, C(3)).by(STAC),
            ],
            &[&[
                n(0.0, 0.3, C(1)).with(&[C(-1)]).by(SPLAT),
                n(0.32, 0.35, C(-1)).by(SAGS).db(-2.0),
            ]],
        )
        .act(&[
            n(1.0, 0.15, C(1)).by(PLOPS).db(-2.0),
            n(1.2, 0.15, C(0)).by(PLOPS).db(-3.0),
            n(1.5, 0.2, C(3)).by(PLOPS),
        ])
        .alone(&[n(0.7, 0.15, C(1)).by(PLOPS).db(-2.0), n(2.05, 0.2, C(3)).by(PLOPS)]),
    ]),
    row(
        "BARITONE HORN",
        [
            // Ole!: a flap of the cape, and one, and one; it scrapes the ground, longer, and longer; it gallops; and hits the cowbell
            // behind the cape: BONG; one of its horns comes off, clonk; the bell swings back: bong, once more; clonk
            own(
                BARITONE_HORN_WIND,
                &[&[n(0.0, 0.15, C(3)).with(&[L(0)]).by(TIN), n(0.16, 0.9, L(0)).by(QUIVERS)]],
            )
            .stays(&[
                n(1.25, 0.2, C(1)).by(TIN).db(-2.0).pan(-0.6),
                n(2.0, 0.8, L(0)).with(&[C(3)]).by(QUIVERS),
                n(2.85, 0.2, C(0)).by(TIN).db(-3.0).pan(0.6),
            ]),
            // POINT TAKEN: ring the bull: a ring spins on a finger, faster; and flies; ting, on the left horn; it likes
            // that; ting, it caught the next one with the right; it hops for joy; and the third one is a truck's tyre;
            // again! again!
            own(
                &[
                    n(-4.0, 0.2, C(1)).by(FLAPS),
                    n(-3.5, 0.2, C(1)).by(FLAPS),
                    n(-3.0, 0.45, C(2)).by(COIN),
                    n(-2.5, 0.45, C(2)).by(COIN).db(1.0),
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
                    n(-3.5, 0.3, C(1)).by(FLAPS).db(-2.0),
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
    )
    .again(&[
        // a jelly was behind it: BLOOP; it wobbles in it to the horns, slower and slower; and is spat out, plop; and the cherry
        // comes down on its head: tink
        own(
            BARITONE_HORN_WIND,
            &[&[n(0.0, 0.3, C(0)).by(BLOOP), n(0.3, 0.6, C(-1)).by(WOBBLES)]],
        )
        .stays(&[
            n(1.0, 0.8, C(-1)).by(WOBBLES).db(-2.0),
            n(1.9, 0.4, C(0)).by(SPITS),
            n(2.35, 0.25, L(0)).by(THUMP).db(-2.0),
            n(2.85, 0.15, T(0)).by(TIN).db(-3.0),
        ]),
        // a paper bull full of sweets was behind it: rrrip; they patter down, all over the page; and its paper head comes down
        // on two: bonk
        own(BARITONE_HORN_WIND, &[&[n(0.0, 0.25, C(1)).with(&[L(0)]).by(SPLAT)]]).stays(&[
            n(0.5, 0.08, C(4)).by(STOP).db(-5.0),
            n(0.65, 0.08, C(3)).by(STOP).db(-4.0),
            n(0.85, 0.08, T(0)).by(STOP).db(-5.0),
            n(1.0, 0.08, C(4)).by(STOP).db(-4.0),
            n(1.2, 0.08, C(2)).by(STOP).db(-5.0),
            n(1.4, 0.08, C(3)).by(STOP).db(-6.0),
            n(2.0, 0.35, L(0)).with(&[C(0)]).by(BONK),
        ]),
    ]),
    row(
        "SOUSAPHONE",
        [
            // Drill set: left, right, and it dives; it growls along under the page, and round you, and up; it bites; a crack; nothing: you
            // hang in the air; and down you go, down, and down; poof; your hat slides after you; and there it stands, with your hat on
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.0, 0.2, C(0)).by(STAC),
                    n(-2.5, 0.4, C(2)).by(FALLS),
                    n(-2.0, 0.45, C(-1)).by(FLUTTER).db(-3.0),
                    n(-1.5, 0.45, C(0)).by(FLUTTER).db(-1.0),
                    n(-1.0, 0.45, C(2)).by(FLUTTER),
                ],
                &[&[
                    n(0.0, 0.17, C(-1)).by(HAULS),
                    n(0.2, 0.17, C(0)).by(GROWL),
                    n(0.4, 0.1, C(3)).by(STOP),
                ]],
            )
            .act(&[
                n(0.74, 0.45, C(4)).by(WHISTLES_DOWN),
                n(1.22, 0.15, L(0)).by(PAT).db(-5.0),
                n(1.34, 0.28, C(1)).by(WHIRRS).db(-5.0),
                n(1.7, 0.28, C(0)).by(RISES).db(-2.0),
                n(2.0, 0.7, C(1)).with(&[C(2), C(3)]),
            ])
            .alone(&[n(2.05, 0.7, C(1)).with(&[C(2), C(3)])]),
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
                    n(-3.5, 0.2, C(-1)).by(STAC).db(-2.0),
                    n(-3.0, 0.3, C(0)).by(STAC),
                    n(-2.5, 0.2, C(-1)).by(STAC).db(-2.0),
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
    )
    .again(&[
        // the growl stops: pop; it looks out: here? there? zip, back in; and out it comes under you, and spins you, and spins; you
        // come to rest, slower, and slower; bump
        own(
            &[
                n(-3.5, 0.2, C(0)).by(STAC),
                n(-3.0, 0.2, C(0)).by(STAC),
                n(-2.5, 0.4, C(2)).by(FALLS),
                n(-2.0, 0.5, C(0)).by(FLUTTER),
                n(-1.4, 0.1, C(3)).by(POP),
                n(-1.2, 0.2, C(1)).by(ASKS).pan(-0.6),
                n(-0.95, 0.2, C(2)).by(ASKS).pan(0.6),
                n(-0.7, 0.18, C(2)).by(FALLS),
            ],
            &[&[n(0.0, 0.17, C(-1)).by(HAULS), n(0.2, 0.35, C(1)).by(SQUIRTS)]],
        )
        .act(&[
            n(0.6, 0.45, C(3)).by(COIN_FAST),
            n(1.05, 0.5, C(2)).by(COIN).db(-1.0),
            n(1.55, 0.8, C(1)).by(SPINS_OUT).db(-2.0),
            n(2.4, 0.2, L(0)).by(STOP),
        ])
        .alone(&[n(0.55, 0.5, C(3)).by(RISES), n(2.2, 0.2, C(-1)).by(PLOPS)]),
        // the third time it strikes oil: it marks time and dives, drills, goes deeper; the bite, a clang, and the jet; a pump
        // beside it, creak; plop, the drill is back in its hole; creak; the well coughs, and runs dry; creak
        own(
            &[
                n(-3.5, 0.2, C(0)).by(STAC),
                n(-3.0, 0.2, C(0)).by(STAC),
                n(-2.5, 0.4, C(2)).by(FALLS),
                n(-2.0, 0.45, C(-1)).by(FLUTTER).db(-3.0),
                n(-1.5, 0.45, C(0)).by(FLUTTER).db(-1.0),
                n(-1.0, 0.45, C(1)).by(FLUTTER),
            ],
            &[&[n(0.0, 0.17, C(-1)).by(HAULS), n(0.2, 0.28, C(0)).by(GROWL)]],
        )
        .act(&[
            n(0.5, 0.12, C(1)).by(CLANG),
            n(0.64, 0.35, C(4)).by(JET),
            n(1.05, 0.2, C(1)).with(&[C(0)]).by(CREAKS).db(1.0),
            n(1.28, 0.24, C(4)).by(JET).db(-2.0),
            n(1.55, 0.2, C(-1)).by(PLOPS),
            n(2.0, 0.12, C(1)).by(CREAKS),
            n(2.17, 0.1, C(2)).by(COUGH),
            n(2.4, 0.3, C(-1)).by(SPLAT),
            n(3.0, 0.24, C(1)).by(CREAKS).db(-2.0),
        ])
        .alone(&[
            n(0.5, 0.12, C(1)).by(CLANG),
            n(0.64, 0.35, C(4)).by(JET),
            n(1.05, 0.2, C(1)).with(&[C(0)]).by(CREAKS).db(1.0),
            n(1.55, 0.2, C(-1)).by(PLOPS),
            n(2.0, 0.12, C(1)).by(CREAKS),
            n(2.17, 0.1, C(2)).by(COUGH),
            n(2.4, 0.3, C(-1)).by(SPLAT),
            n(3.0, 0.24, C(1)).by(CREAKS).db(-2.0),
        ]),
    ]),
    row(
        "OPHICLEIDE",
        [
            // Whiplash: a rattle on its tail; eh?; EH?; it hangs there trembling; all eleven keys; crack; snap, and it has bolted you:
            // down you go; it feels queasy; a burp; and plop, there you are again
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
                &[&[n(0.0, 0.1, C(3)).with(&[C(0)]).by(KA), n(0.12, 0.2, C(0)).by(STAC)]],
            )
            .act(&[
                n(0.4, 0.08, C(3)).by(KA),
                n(0.52, 0.42, C(0)).by(FALLS),
                n(1.0, 0.44, C(0)).by(DIZZY),
                n(1.5, 0.2, L(0)).by(GROWL),
                n(1.75, 0.15, C(-1)).by(STAC),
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
                n(3.15, 0.12, S(6)).by(STOP),
                n(3.31, 0.12, S(7)).by(STOP),
            ])
            .off(&[
                n(0.0, 0.2, S(4)).with(&[S(0)]).by(STOP),
                n(0.25, 0.2, S(2)).by(STOP),
                n(0.5, 0.35, S(0)).by(SAGS),
                n(1.0, 0.25, C(3)).by(POP),
            ]),
            // BAD HAIR DAY: a beauty parlour, a slow chord; two slices of cucumber: pop, pop; pat, pat on the eyes; something hums under
            // a lid; and they open: the ugliest chord it has, short on everybody, each higher; a mirror: ting; her own chord; and she
            // crumbles; and it eats the slice
            own(
                &[
                    n(-4.0, 0.9, C(0)).with(&[C(1), C(2)]).by(SOFT),
                    n(-3.0, 0.45, C(1)).with(&[C(2), C(3)]).by(SOFT),
                    n(-2.5, 0.15, S(6)).by(POP),
                    n(-1.5, 0.15, S(7)).by(POP),
                    n(-1.0, 0.14, C(-1)).by(PAT),
                    n(-0.8, 0.28, T(0)).by(HUM_THIN),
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
    )
    .again(&[
        // the second time it gets the vet's cone: clack, down it comes; and it cannot get at you any more: snap, tock; snap,
        // tock; snap, tock; and a sigh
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
            n(0.5, 0.12, C(-1)).by(CLICK).db(4.0),
            n(1.0, 0.08, C(3)).by(KA),
            n(1.13, 0.12, C(-1)).by(CLICK).db(4.0),
            n(1.5, 0.08, C(3)).by(KA).db(-1.0),
            n(1.63, 0.12, C(-1)).by(CLICK).db(3.0),
            n(2.0, 0.08, C(3)).by(KA).db(-2.0),
            n(2.13, 0.12, C(-1)).by(CLICK).db(2.0),
            n(2.35, 0.9, C(0)).by(SIGH),
        ]),
        // the third time it jumps out of its skin: a rip, right up it; crack; out it slides; and there it stands with nothing on,
        // and trembles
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
                n(-0.95, 0.28, C(-1)).by(RUNS_UP),
                n(-0.64, 0.13, C(1)).by(RIPS).db(1.0),
            ],
            &[&[n(0.0, 0.1, C(3)).with(&[C(0)]).by(KA), n(0.14, 0.45, C(2)).by(FALLS)]],
        )
        .act(&[
            n(1.0, 0.9, C(2)).by(TREMBLES).db(-4.0),
            n(2.0, 0.9, C(2)).by(TREMBLES).db(-7.0),
        ]),
    ]),
];
