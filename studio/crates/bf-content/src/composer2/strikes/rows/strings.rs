//! The bowed and the plucked strings.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S};
use super::ways::*;
use super::{OUT, Row, by_path, n, own, row};
use crate::composer2::idiom::Way;

/// The bow's wood on the string, a finger on it, and one that lets it snap back on the fingerboard.
const WOOD: &[Way] = &[Way::Tech(Technique::ColLegno)];
const PIZZ: &[Way] = &[Way::Tech(Technique::Pizzicato)];
const SNAP: &[Way] = &[Way::Tech(Technique::SnapPizz)];
/// The bow: hammered, thrown, trembling, trembling out of nothing and into it.
const HAMMERED: &[Way] = &[Way::Tech(Technique::Martele)];
const THROWN: &[Way] = &[Way::Tech(Technique::Spiccato)];
const TREMBLES: &[Way] = &[Way::Tech(Technique::Tremolo)];
const TREMBLES_UP: &[Way] = &[Way::Tech(Technique::Tremolo), Way::Hairpin(0.15, 1.0)];
const SMOKE: &[Way] = &[Way::Tech(Technique::Tremolo), Way::Hairpin(0.8, 0.05)];
/// Right at the bridge: a creak that climbs, a scratch, a screech that falls.
const CREAKS: &[Way] = &[Way::Bow(0.05), Way::Slide(200.0)];
const SCRATCHES: &[Way] = &[Way::Bow(0.05), Way::Tech(Technique::Tremolo), Way::Hairpin(0.2, 1.0)];
const SCREECHES: &[Way] = &[Way::Bow(0.06), Way::Tech(Technique::Tremolo), Way::Slide(-1200.0)];
/// A bass with the bow: a note, one that slides up, one that slides down an octave, one that groans.
const BOW: &[Way] = &[Way::Tech(Technique::Arco)];
const BOW_UP: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(500.0)];
const BOW_DOWN: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(-1200.0)];
const BOW_COMES: &[Way] = &[Way::Tech(Technique::Arco), Way::Hairpin(0.1, 1.0)];
/// A thumb that slaps, a finger that pops.
const POPS: &[Way] = &[Way::Tech(Technique::Pop)];
/// A guitar: the string dead, under the palm, trembling, tapped, chiming, squealing.
const DEAD: &[Way] = &[Way::Dead];
const PALM: &[Way] = &[Way::Mute(Mute::Muted)];
const TREM_UP: &[Way] = &[Way::Trem, Way::Slide(400.0)];
const TAPPED: &[Way] = &[Way::Tech(Technique::Tapped)];
const CHIME: &[Way] = &[Way::Chime];
const SQUEALS: &[Way] = &[Way::Tech(Technique::PinchHarmonic), Way::Vibrato(50.0)];
/// Rubber drawn out, a quarter step at a time; and a string that hums on.
const STRETCH: &[Way] = &[Way::Slide(100.0)];
const SMEAR: &[Way] = &[Way::BendUp(200.0)];
/// What grows out of nothing, up a fifth: a ball that rolls nearer.
const GROWS: &[Way] = &[Way::Slide(700.0), Way::Hairpin(0.2, 1.0)];
/// It sings with nothing more to say.
const SINGS: &[Way] = &[Way::Vibrato(28.0)];

pub(super) const ROWS: [Row; 10] = [
    row(
        "VIOLIN",
        [
            // Bow blade: a salute, stopped dead; thrown; a cut, two notes at once; the cork pops off, and clinks down
            own(
                &[n(-3.5, 1.2, C(1)).by(COMES), n(-1.0, 0.45, C(2)).by(RISES)],
                &[&[n(0.0, 0.4, C(3)).with(&[C(1)]).by(HAMMERED)]],
            )
            .act(&[
                n(1.0, 0.15, C(-1)).by(PIZZ),
                n(1.5, 0.15, C(4)).by(WOOD),
                n(1.75, 0.15, C(4)).by(WOOD).db(-4.0),
            ]),
            // PIZZICATO: drawn, and drawn, and drawn; a fan of arrows
            own(
                &[
                    n(-3.5, 0.7, C(0)).by(CREAKS),
                    n(-2.5, 0.7, C(1)).by(CREAKS),
                    n(-1.5, 0.95, C(2)).by(CREAKS),
                ],
                &[
                    &[
                        n(0.0, 0.15, C(4)).by(PIZZ),
                        n(0.17, 0.15, C(3)).by(PIZZ),
                        n(0.34, 0.15, C(2)).by(PIZZ),
                        n(0.5, 0.4, C(0)).by(SNAP),
                    ],
                    &[n(0.0, 0.15, C(2)).by(PIZZ), n(0.17, 0.3, C(1)).by(SNAP)],
                    &[n(0.0, 0.15, C(3)).by(PIZZ), n(0.17, 0.3, C(-1)).by(SNAP)],
                ],
            ),
            // TREMOLO: rubbed, faster, till it smokes; three slashes; and it smokes on
            own(
                &[
                    n(-4.0, 0.9, C(0)).by(TREMBLES).db(-4.0),
                    n(-3.0, 0.9, C(1)).by(TREMBLES).db(-2.0),
                    n(-2.0, 1.45, C(2)).by(TREMBLES_UP),
                ],
                &[
                    &[
                        n(0.0, 0.18, C(2)).by(HAMMERED),
                        n(0.2, 0.18, C(1)).by(HAMMERED),
                        n(0.4, 0.4, C(0)).by(HAMMERED),
                    ],
                    &[
                        n(0.0, 0.18, C(3)).by(HAMMERED),
                        n(0.2, 0.18, C(2)).by(HAMMERED),
                        n(0.4, 0.4, C(1)).by(HAMMERED),
                    ],
                    &[
                        n(0.0, 0.18, C(4)).by(HAMMERED),
                        n(0.2, 0.18, C(3)).by(HAMMERED),
                        n(0.4, 0.5, C(2)).by(HAMMERED),
                    ],
                ],
            )
            .stays(&[n(3.0, 0.9, C(2)).by(SMOKE)]),
            // SCREECH: everybody puts something on their ears; the bow is laid on; and drawn, right at the bridge
            own(
                &[
                    n(-3.5, 0.15, C(-1)).by(PIZZ),
                    n(-2.5, 0.5, C(0)).by(SOFT).db(-3.0),
                    n(-1.5, 0.95, C(1)).by(SCRATCHES),
                ],
                &[&[n(0.0, 1.8, C(4)).by(SCREECHES)]],
            ),
        ],
    ),
    row(
        "VIOLA",
        [
            // Counting rests: tick, tock; it hops on you: tick, tock, tick; and the spring jumps out
            own(
                &[
                    n(-3.0, 0.15, C(2)).by(WOOD),
                    n(-2.0, 0.15, C(0)).by(WOOD),
                    n(-1.5, 0.95, C(1)).by(RISES),
                ],
                &[&[n(0.0, 0.3, C(0)).by(PIZZ)]],
            )
            .act(&[
                n(1.0, 0.15, C(2)).by(WOOD),
                n(2.0, 0.15, C(0)).by(WOOD),
                n(3.0, 0.15, C(2)).by(WOOD),
            ])
            .off(&[n(0.0, 0.15, C(0)).by(SNAP), n(0.17, 1.2, C(2)).by(BOING)]),
            // DOUBLE STOP: click click, click click: tongs; a nip; and into the water
            own(
                &[
                    n(-3.5, 0.12, C(2)).by(WOOD),
                    n(-3.33, 0.12, C(2)).by(WOOD),
                    n(-2.5, 0.12, C(3)).by(WOOD),
                    n(-2.33, 0.12, C(3)).by(WOOD),
                    n(-1.0, 0.45, C(1)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.35, C(2)).with(&[C(0)]).by(HAMMERED)],
                    &[n(0.0, 0.9, C(1)).with(&[C(-1)]).by(SMOKE)],
                ],
            ),
            // MELODY AT LAST: it clears its throat; a tune, at last; its best four notes; and somebody pulls the zip shut
            own(
                &[
                    n(-4.0, 0.15, C(-1)).by(THROWN),
                    n(-3.75, 0.15, C(-1)).by(THROWN),
                    n(-3.0, 2.4, C(1)).by(COMES),
                ],
                &[
                    &[n(0.0, 0.95, S(4)).by(SINGS)],
                    &[n(0.0, 0.95, S(7)).by(SINGS)],
                    &[n(0.0, 0.95, S(5)).by(SINGS)],
                    &[n(0.0, 0.45, S(2)).by(SINGS)],
                ],
            )
            .stays(&[
                n(1.0, 0.95, S(7)).by(SINGS),
                n(2.0, 0.95, S(5)).by(SINGS),
                n(3.0, 0.45, S(2)).by(SINGS),
                n(3.5, 0.3, C(2)).by(RISES),
            ])
            .band(&[(0.3, 3.0, -4.0)]),
            // VIOLA JOKE: ba, dum; tss: it is the lid of its own case; bump, bump; up it goes; and all of them laugh
            own(
                &[n(-3.0, 0.3, C(0)).by(PIZZ).hard(), n(-2.5, 0.3, C(-1)).by(PIZZ).hard()],
                &[&[n(0.0, 0.12, C(-1)).by(SNAP), n(0.13, 0.8, C(3)).by(SMOKE)]],
            )
            .stays(&[
                n(1.0, 0.2, C(-1)).by(PIZZ),
                n(1.5, 0.2, C(-1)).by(PIZZ).db(1.0),
                n(2.0, 0.2, C(0)).by(SNAP),
                n(2.5, 0.15, C(4)).by(THROWN),
                n(2.67, 0.15, C(3)).by(THROWN),
                n(2.84, 0.15, C(2)).by(THROWN),
                n(3.0, 0.15, C(4)).by(THROWN),
                n(3.17, 0.15, C(3)).by(THROWN),
                n(3.34, 0.15, C(2)).by(THROWN),
            ]),
        ],
    ),
    by_path("CELLO"),
    row(
        "CONTRABASS",
        [
            // Walking bass: something big walks over; stamps; and walks away on tiptoe as if it had not been there
            own(
                &[
                    n(-4.0, 0.6, S(0)).by(PIZZ),
                    n(-3.0, 0.6, S(1)).by(PIZZ),
                    n(-2.0, 0.6, S(2)).by(PIZZ),
                    n(-1.0, 0.45, S(3)).by(PIZZ),
                ],
                &[&[n(0.0, 0.7, C(0)).by(SLAP)]],
            )
            .stays(&[
                n(1.5, 0.15, C(3)).by(PIZZ).db(-2.0),
                n(2.0, 0.15, C(4)).by(PIZZ).db(-3.0),
                n(2.5, 0.15, C(3)).by(PIZZ).db(-4.0),
                n(3.0, 0.15, C(4)).by(PIZZ).db(-6.0),
            ]),
            // SLAP BASS: a trunk sniffs its way over; slap; it sucks you up; pop
            own(
                &[
                    n(-3.5, 0.7, C(0)).by(BOW_UP),
                    n(-2.5, 0.7, C(1)).by(BOW_UP),
                    n(-1.0, 0.45, C(2)).by(BOW_UP),
                ],
                &[
                    &[n(0.0, 0.3, C(2)).by(SLAP), n(0.5, 0.14, C(0)).by(DEAD)],
                    &[n(0.0, 0.4, C(3)).by(SNAP)],
                ],
            )
            .stays(&[n(1.0, 0.5, C(1)).by(BOW_UP), n(1.5, 0.4, C(4)).by(SNAP)]),
            // DOUBLE TIME: tap shoes: tip-tap, tip-tap; it bows, and slips; and down it comes
            own(
                &[
                    n(-4.0, 0.15, C(2)).by(WOOD),
                    n(-3.0, 0.15, C(2)).by(WOOD),
                    n(-2.75, 0.15, C(3)).by(WOOD),
                    n(-2.5, 0.15, C(2)).by(WOOD),
                    n(-2.0, 0.15, C(3)).by(WOOD),
                    n(-1.75, 0.15, C(2)).by(WOOD),
                    n(-1.5, 0.15, C(3)).by(WOOD),
                    n(-1.0, 0.15, C(2)).by(WOOD),
                    n(-0.75, 0.15, C(3)).by(WOOD),
                ],
                &[
                    &[n(0.0, 0.17, C(3)).by(WOOD), n(0.25, 0.2, C(1)).by(SLAP)],
                    &[n(0.0, 0.17, C(4)).by(WOOD), n(0.25, 0.2, C(2)).by(SLAP)],
                    &[n(0.0, 0.17, C(3)).by(WOOD), n(0.25, 0.2, C(0)).by(SLAP)],
                    &[n(0.0, 0.17, C(4)).by(WOOD), n(0.25, 0.2, C(-1)).by(SLAP)],
                ],
            )
            .stays(&[n(2.25, 0.65, C(4)).by(BOW_DOWN), n(3.0, 0.4, C(-1)).by(SLAP)]),
            // THE ELEPHANT: boom; boom, nearer; it treads on them; and what it ran from: tiny feet
            own(
                &[
                    n(-4.0, 0.6, C(0)).by(PIZZ).db(-8.0),
                    n(-3.0, 0.6, C(0)).by(PIZZ).db(-5.0),
                    n(-2.0, 0.6, C(0)).by(PIZZ).db(-2.0),
                    n(-1.0, 0.45, C(1)).by(BOW_COMES),
                ],
                &[
                    &[n(0.0, 0.45, C(-1)).with(&[C(2)]).by(BOW)],
                    &[n(0.0, 0.45, C(0)).with(&[C(3)]).by(BOW)],
                    &[n(0.0, 0.45, C(1)).with(&[C(3)]).by(BOW)],
                    &[n(0.0, 0.9, C(-1)).with(&[C(2)]).by(BOW)],
                ],
            )
            .stays(&[
                n(2.5, 0.12, C(5)).by(PIZZ).pan(-0.7),
                n(2.67, 0.12, C(4)).by(PIZZ).pan(-0.4),
                n(2.84, 0.12, C(5)).by(PIZZ).pan(-0.1),
                n(3.0, 0.12, C(4)).by(PIZZ).pan(0.2),
                n(3.17, 0.12, C(5)).by(PIZZ).pan(0.5),
                n(3.34, 0.12, C(4)).by(PIZZ).pan(0.8),
            ]),
        ],
    ),
    row(
        "OCTOBASS",
        [
            // Lever punch: click by click it is drawn; pow; thumbs up; and it clicks home
            own(
                &[
                    n(-2.5, 0.15, C(1)).by(WOOD),
                    n(-2.0, 0.15, C(2)).by(WOOD),
                    n(-1.5, 0.15, C(3)).by(WOOD),
                    n(-1.0, 0.15, C(4)).by(WOOD),
                ],
                &[&[n(0.0, 0.9, C(1)).with(&[C(3)]).by(HAMMERED)]],
            )
            .stays(&[
                n(1.0, 0.3, C(4)).by(SNAP),
                n(2.0, 0.15, C(3)).by(WOOD),
                n(2.5, 0.15, C(2)).by(WOOD).db(-1.0),
                n(3.0, 0.15, C(1)).by(WOOD).db(-2.0),
                n(3.5, 0.15, C(0)).by(WOOD).db(-3.0),
            ]),
            // FOOT PEDAL: a toe taps, and taps; the pedal; and it taps on, waiting
            own(
                &[
                    n(-3.0, 0.15, C(2)).by(WOOD),
                    n(-2.0, 0.15, C(2)).by(WOOD),
                    n(-1.5, 0.95, C(1)).by(BOW_UP),
                ],
                &[&[n(0.0, 0.7, C(2)).by(SLAP)]],
            )
            .stays(&[
                n(1.0, 0.15, C(2)).by(WOOD),
                n(2.0, 0.15, C(2)).by(WOOD).db(-1.0),
                n(3.0, 0.15, C(2)).by(WOOD).db(-2.0),
            ]),
            // SEVEN LEVERS: seven clacks; seven fists, one after the other
            own(
                &[
                    n(-4.0, 0.15, S(0)).by(WOOD),
                    n(-3.75, 0.15, S(1)).by(WOOD),
                    n(-3.5, 0.15, S(2)).by(WOOD),
                    n(-3.25, 0.15, S(3)).by(WOOD),
                    n(-3.0, 0.15, S(4)).by(WOOD),
                    n(-2.75, 0.15, S(5)).by(WOOD),
                    n(-2.5, 0.15, S(6)).by(WOOD),
                    n(-1.0, 0.45, C(3)).by(BOW_UP),
                ],
                &[
                    &[n(0.0, 0.4, S(7)).by(SNAP)],
                    &[n(0.0, 0.4, S(6)).by(SNAP)],
                    &[n(0.0, 0.4, S(5)).by(SNAP)],
                    &[n(0.0, 0.4, S(4)).by(SNAP)],
                    &[n(0.0, 0.4, S(2)).by(SNAP)],
                    &[n(0.0, 0.4, S(1)).by(SNAP)],
                    &[n(0.0, 0.9, S(0)).with(&[S(7)]).by(SNAP)],
                ],
            ),
            // BELOW HEARING: a hatch, a rope, a cork; nothing; and the cellar goes off
            own(
                &[
                    n(-3.0, 0.2, C(1)).by(WOOD),
                    n(-1.5, 0.2, C(2)).by(PIZZ).db(-4.0),
                    n(-1.0, 0.2, C(3)).by(PIZZ).db(-8.0),
                ],
                &[&[n(0.0, 2.2, C(0)).with(&[C(3)]).by(TREMBLES)]],
            )
            .band(&[(-2.0, -0.5, OUT)]),
        ],
    ),
    by_path("HARP"),
    by_path("UKULELE"),
    by_path("ACOUSTIC"),
    row(
        "ELECTRIC",
        [
            // Lightning riff: plugged in; it jolts; zap; and a skeleton hops, and drops back in
            own(
                &[
                    n(-3.5, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.17, C(0)).by(PALM),
                    n(-2.5, 0.17, C(1)).by(PALM),
                    n(-2.25, 0.17, C(1)).by(PALM),
                    n(-2.0, 0.17, C(2)).by(PALM),
                    n(-1.75, 0.17, C(2)).by(PALM),
                    n(-1.0, 0.48, C(3)).by(TREM_UP),
                ],
                &[&[n(0.0, 1.0, C(0)).with(&[C(2), C(3)])]],
            )
            .act(&[
                n(1.5, 0.2, C(3)).by(CHIME),
                n(1.75, 0.2, C(4)).by(CHIME),
                n(2.0, 0.2, C(5)).by(CHIME),
                n(2.5, 0.6, C(1)).by(FALLS),
            ]),
            // DISTORTION: a knob turned up, and up, and up; it jumps off on its spring
            own(
                &[
                    n(-3.5, 0.45, C(0)).by(PALM).db(-6.0),
                    n(-3.0, 0.45, C(0)).by(PALM).db(-4.0),
                    n(-2.5, 0.45, C(0)).db(-2.0),
                    n(-2.0, 0.9, C(0)),
                    n(-1.0, 0.48, C(1)).by(RISES),
                ],
                &[&[n(0.0, 1.4, C(3)).by(SQUEALS)]],
            )
            .stays(&[n(2.25, 1.2, C(1)).by(BOING)]),
            // TAPPING: knuckles cracked; ten fingers, up and down the neck, on everybody's head
            own(
                &[
                    n(-3.5, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.14, C(0)).by(DEAD),
                    n(-2.0, 0.24, C(0)).by(TAPPED),
                    n(-1.75, 0.24, C(1)).by(TAPPED),
                    n(-1.5, 0.24, C(2)).by(TAPPED),
                    n(-1.25, 0.24, C(3)).by(TAPPED),
                    n(-1.0, 0.24, C(4)).by(TAPPED),
                    n(-0.75, 0.24, C(5)).by(TAPPED),
                ],
                &[
                    &[
                        n(0.0, 0.17, C(2)).by(TAPPED),
                        n(0.18, 0.17, C(4)).by(TAPPED),
                        n(0.36, 0.17, C(3)).by(TAPPED),
                        n(0.54, 0.4, C(5)).by(TAPPED),
                    ],
                    &[
                        n(0.0, 0.17, C(1)).by(TAPPED),
                        n(0.18, 0.17, C(3)).by(TAPPED),
                        n(0.36, 0.17, C(2)).by(TAPPED),
                        n(0.54, 0.4, C(4)).by(TAPPED),
                    ],
                    &[
                        n(0.0, 0.17, C(0)).by(TAPPED),
                        n(0.18, 0.17, C(2)).by(TAPPED),
                        n(0.36, 0.17, C(1)).by(TAPPED),
                        n(0.54, 0.8, C(3)).by(TAPPED),
                    ],
                ],
            ),
            // GUITAR SMASH: a chord, one more; swung over the head; all of it; and its neck comes down later
            own(
                &[
                    n(-3.5, 0.4, C(0)).with(&[C(1), C(2)]),
                    n(-3.0, 0.9, C(1)).with(&[C(2), C(3)]),
                    n(-2.0, 1.45, C(2)).by(&[Way::Wobble(200.0, 1.8), Way::Hairpin(0.4, 1.0)]),
                ],
                &[&[n(0.0, 1.6, C(1)).with(&[C(-1), C(0), C(2), C(3)])]],
            )
            .stays(&[n(2.0, 0.17, C(0)).by(DEAD), n(2.2, 1.2, C(4)).by(QUIVERS).db(-4.0)]),
        ],
    ),
    row(
        "BASS GUITAR",
        [
            // Pick toss: swung, swung; hop, hop over the page; it hums in the glass, and sinks
            own(
                &[
                    n(-3.5, 0.24, C(1)).by(POPS),
                    n(-3.0, 0.24, C(2)).by(POPS),
                    n(-2.0, 0.4, C(3)).by(CHIME),
                    n(-1.0, 0.4, C(4)).by(CHIME),
                ],
                &[&[n(0.0, 0.15, C(0)), n(0.16, 0.15, C(2)), n(0.32, 0.6, C(3))]],
            )
            .act(&[n(1.5, 1.1, C(3)).by(QUIVERS), n(2.75, 0.8, C(1)).by(SAGS).db(-3.0)]),
            // FRET SLIDE: planks, planks, pins; it rolls down the lane, strike; a stamp, and the last pin falls over
            own(
                &[
                    n(-3.5, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.14, C(1)).by(DEAD),
                    n(-2.5, 0.14, C(2)).by(DEAD),
                    n(-2.0, 0.24, C(3)).by(POPS),
                    n(-1.5, 0.95, C(0)).by(GROWS),
                ],
                &[&[n(0.0, 0.17, C(3)).by(POPS), n(0.18, 0.7, C(1)).by(SMEAR)]],
            )
            .stays(&[n(2.25, 0.2, C(-1)).by(SLAP), n(2.67, 0.3, C(4)).by(POPS)]),
            // HEADSTOCK SWING: a bat; a miss, a miss; and it is out of the park; and somebody catches it
            own(
                &[
                    n(-4.0, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.5, C(2)).by(FALLS),
                    n(-2.0, 0.5, C(2)).by(FALLS),
                    n(-1.0, 0.45, C(0)).by(RISES),
                ],
                &[&[n(0.0, 0.14, C(4)).by(SLAP), n(0.15, 1.0, C(-1)).with(&[C(1), C(2)])]],
            )
            .stays(&[n(1.25, 1.2, C(4)).by(FALLS), n(2.75, 0.2, C(0)).by(DEAD)]),
            // SLINGSHOT: stretched, a bit more, a bit more; it flies; snap; swish, swish; boing
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(SLAP),
                    n(-3.0, 0.45, H(0)).by(STRETCH),
                    n(-2.5, 0.45, H(1)).by(STRETCH),
                    n(-2.0, 0.45, H(2)).by(STRETCH),
                    n(-1.5, 0.95, H(3)).by(STRETCH),
                ],
                &[&[n(0.0, 0.8, L(0)).with(&[L(3)]).by(SLAP)]],
            )
            .stays(&[
                n(2.0, 0.2, C(3)).by(POPS),
                n(2.5, 0.4, C(2)).by(RISES),
                n(3.0, 0.4, C(3)).by(FALLS),
                n(3.5, 0.5, C(1)).by(BOING),
            ]),
        ],
    ),
];
