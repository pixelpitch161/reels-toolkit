//! The bowed and the plucked strings.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{OUT, Row, n, own, row};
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
/// An arrow that sticks and hums.
const HUMS: &[Way] = &[
    Way::Tech(Technique::Tremolo),
    Way::Wobble(60.0, 12.0),
    Way::Hairpin(1.0, 0.05),
];
/// A worm looks out; a loop over the page, up, and down into its mark; so high that it is gone.
const SQUEAKS: &[Way] = &[Way::Bow(0.05), Way::Slide(400.0)];
const SWOONS: &[Way] = &[Way::Slide(900.0), Way::Vibrato(40.0)];
const SINKS: &[Way] = &[Way::Slide(-900.0), Way::Vibrato(40.0)];
const GONE: &[Way] = &[Way::Slide(2400.0), Way::Hairpin(1.0, 0.02)];
/// Plucked, and off with it, up an octave; a chord that goes flat.
const PLUCKED_UP: &[Way] = &[Way::Tech(Technique::Pizzicato), Way::Slide(1200.0)];
const BROKEN: &[Way] = &[Way::Slide(-150.0)];
/// A plucked string that trembles on; one struck right at the bridge; one under the thumb, dead.
const TREM: &[Way] = &[Way::Trem];
const NEAR: &[Way] = &[Way::At(0.05)];
const THUMB: &[Way] = &[Way::Dead, Way::Pluck(Technique::Thumb)];
/// A plucked string that slides: something shoots up; the water runs off; a string wound up a step more, a creak; a
/// gulp; a call that rises.
const GROWN: &[Way] = &[Way::Slide(1200.0)];
const EBBS: &[Way] = &[Way::Slide(-1200.0)];
const WOUND: &[Way] = &[Way::Slide(300.0)];
const GLUP: &[Way] = &[Way::Slide(-400.0)];
const CALLS: &[Way] = &[Way::Slide(700.0), Way::At(0.05)];
/// A string that is out of tune, and more, and more.
const FLATTER: &[Way] = &[Way::Slide(-300.0)];
const FLATTEST: &[Way] = &[Way::Slide(-450.0)];
/// A nail drawn down a wound string: something hot goes out. A nail over every string: a hundred picks. Paper.
const HISSES: &[Way] = &[Way::Trem, Way::Pluck(Technique::Nails), Way::Slide(-1200.0)];
const RAKED: &[Way] = &[Way::Trem, Way::Pluck(Technique::Picked), Way::At(0.05)];
const RUSTLES: &[Way] = &[Way::Trem, Way::Pluck(Technique::Nails), Way::At(0.05)];
/// The one who never looks back: a bolt caught; a fuse; a leg put on; the rudest note there is; two crossed legs.
const CAUGHT: &[Way] = &[Way::BendUp(200.0), Way::At(0.05)];
const FIZZES: &[Way] = &[Way::Trem, Way::At(0.05), Way::Slide(700.0)];
const BZZT: &[Way] = &[Way::Trem, Way::At(0.05)];
const FUZZ: &[Way] = &[Way::Trem, Way::Vibrato(50.0)];
const WOBBLES: &[Way] = &[Way::Wobble(250.0, 2.5)];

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
    row(
        "CELLO",
        [
            // Hold still: an apple is put on your head; the bow is bent, and bent, and bent: do not breathe; it is let
            // go; it sticks in the apple, and hums; a bite; and the apple is off
            own(
                &[
                    n(-3.5, 0.12, C(3)).by(PIZZ),
                    n(-3.35, 0.3, L(0)).by(CREAKS),
                    n(-3.0, 0.45, L(1)).by(CREAKS),
                    n(-2.5, 0.45, L(2)).by(CREAKS),
                    n(-1.0, 0.18, L(0)).by(SNAP),
                    n(-0.8, 0.28, C(3)).by(RISES).db(-6.0),
                ],
                &[&[n(0.0, 0.12, L(0)).by(SNAP), n(0.14, 0.5, C(0)).by(HUMS)]],
            )
            .act(&[
                n(1.0, 0.2, C(3)).by(PIZZ),
                n(1.5, 0.3, C(4)).by(SQUEAKS),
                n(2.4, 0.15, C(4)).by(SQUEAKS),
                n(2.6, 0.15, C(4)).by(SQUEAKS),
                n(3.0, 0.4, C(2)).by(CREAKS),
                n(3.5, 0.4, C(3)).by(CREAKS),
            ])
            .off(&[n(0.0, 0.12, C(3)).by(SNAP), n(0.15, 0.9, L(0)).by(SMOKE)])
            .band(&[(-2.0, -1.0, -20.0)]),
            // LOVE AT FIRST SHOT: a heart beats, and beats; twang; it sails, and sinks into you; love: a harp's run;
            // you go to it; and it leaves you: rrrip; and a chord with a crack in it
            own(
                &[
                    n(-3.5, 0.17, L(0)).by(PIZZ),
                    n(-3.3, 0.17, L(0)).by(PIZZ).db(-3.0),
                    n(-3.0, 0.17, L(0)).by(PIZZ),
                    n(-2.82, 0.17, L(0)).by(PIZZ).db(-3.0),
                    n(-2.5, 0.14, L(0)).by(PIZZ),
                    n(-2.35, 0.17, L(0)).by(PIZZ).db(-3.0),
                    n(-2.0, 0.18, L(0)).by(SNAP),
                    n(-1.8, 0.6, C(1)).by(SWOONS),
                    n(-1.2, 0.65, C(4)).by(SINKS).slur(),
                ],
                &[&[
                    n(0.0, 0.45, C(0)).with(&[C(-2), C(-1), C(1), C(2)]).by(SINGS),
                    n(0.5, 0.1, C(2)).by(PIZZ),
                    n(0.6, 0.1, C(3)).by(PIZZ),
                    n(0.7, 0.1, C(4)).by(PIZZ),
                    n(0.8, 0.4, C(5)).by(PIZZ),
                ]],
            )
            .act(&[
                n(1.5, 0.2, C(2)).by(PIZZ),
                n(2.0, 0.2, C(1)).by(PIZZ),
                n(2.5, 0.2, C(2)).by(PIZZ),
                n(3.0, 0.2, C(1)).by(PIZZ),
                n(3.55, 0.3, C(0)).by(PIZZ),
            ])
            .off(&[
                n(0.0, 0.45, T(0)).by(SCRATCHES),
                n(0.6, 1.2, C(0)).with(&[C(-1), C(1)]).by(BROKEN),
            ]),
            // TAKE A BOW: a plank, a bow; a plank, a bow; it is raised; it comes down on you; and up from below; and
            // off it goes, and trips
            own(
                &[
                    n(-3.0, 0.2, C(2)).by(STAC),
                    n(-2.75, 0.5, C(0)).with(&[C(1)]).by(SOFT),
                    n(-2.0, 0.2, C(2)).by(STAC),
                    n(-1.75, 0.5, C(0)).with(&[C(-1)]).by(SOFT),
                    n(-1.0, 0.45, L(0)).by(TREMBLES_UP),
                ],
                &[
                    &[n(0.0, 0.3, L(3)).with(&[L(0), L(2)]).by(SNAP)],
                    &[n(0.0, 0.5, C(0)).with(&[C(-3), C(2)]).by(PLUCKED_UP)],
                ],
            )
            .act(&[
                n(1.0, 0.4, C(-1)).by(SMOKE),
                n(1.5, 0.3, C(2)).by(SAGS),
                n(3.0, 0.2, C(-1)).by(PIZZ),
            ]),
            // LAST TRY: a sigh; bent, bent, bent; twang: up and away; nothing; nothing; and it comes down behind you,
            // on everybody; a screech; two bits of it; and one that is late
            own(
                &[
                    n(-3.5, 0.1, T(0)).by(PIZZ).db(-4.0),
                    n(-3.3, 0.28, L(2)).by(CREAKS),
                    n(-3.0, 0.45, L(1)).by(CREAKS),
                    n(-2.5, 0.45, L(0)).by(CREAKS),
                    n(-2.0, 0.18, L(0)).by(SNAP).hard(),
                    n(-1.8, 0.9, C(0)).by(GONE),
                ],
                &[&[
                    n(0.0, 0.2, L(0)).with(&[L(2), L(3)]).by(SNAP),
                    n(0.2, 1.0, L(0)).with(&[L(2)]).by(SMOKE),
                ]],
            )
            .stays(&[
                n(1.25, 0.4, C(4)).by(SCREECHES),
                n(1.85, 0.15, L(0)).by(PIZZ).pan(-0.6),
                n(2.0, 0.15, L(1)).by(PIZZ).pan(0.6),
                n(2.4, 0.1, T(0)).by(PIZZ),
            ])
            .band(&[(-1.2, -0.5, OUT)]),
        ],
    ),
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
    row(
        "HARP",
        [
            // Glissando: it slides on its belly, every string, faster and faster; slap, a wet tail on glass, and the ice
            // cracks up; tink: the ball is back on its nose; and glup, a fish
            own(
                &[
                    n(-3.0, 0.4, S(-7)).db(-5.0),
                    n(-2.7, 0.4, S(-6)).db(-5.0),
                    n(-2.44, 0.4, S(-5)).db(-4.5),
                    n(-2.2, 0.4, S(-4)).db(-4.0),
                    n(-1.98, 0.4, S(-3)).db(-3.5),
                    n(-1.78, 0.4, S(-2)).db(-3.0),
                    n(-1.6, 0.4, S(-1)).db(-2.5),
                    n(-1.43, 0.4, S(0)).db(-2.0),
                    n(-1.28, 0.4, S(1)).db(-2.0),
                    n(-1.14, 0.4, S(2)).db(-1.5),
                    n(-1.01, 0.4, S(3)).db(-1.0),
                    n(-0.89, 0.35, S(4)).db(-0.5),
                    n(-0.78, 0.25, S(5)),
                    n(-0.68, 0.17, S(6)),
                    n(-0.59, 0.08, S(7)),
                ],
                &[&[
                    n(0.0, 0.14, C(-1)).with(&[L(0), C(0)]).by(NEAR),
                    n(0.15, 0.08, T(3)).by(NEAR),
                    n(0.23, 0.08, T(1)).by(NEAR),
                    n(0.31, 0.08, T(2)).by(NEAR),
                    n(0.39, 0.3, T(0)).by(NEAR),
                ]],
            )
            .stays(&[n(1.0, 0.5, T(1)).by(CHIME), n(2.0, 0.4, C(-1)).by(GLUP)]),
            // HARP SEAL: it bends: creak; and is strung; five herrings are drawn, a string each; and five wet smacks;
            // it slides through and eats them: chomp, chomp, chomp, glup
            own(
                &[
                    n(-3.6, 0.5, L(0)).by(WOUND),
                    n(-3.0, 0.15, C(2)).with(&[C(3)]).by(DEAD),
                    n(-2.0, 0.3, C(0)).by(WOUND),
                    n(-1.5, 0.3, C(1)).by(WOUND),
                    n(-1.0, 0.3, C(2)).by(WOUND),
                ],
                &[
                    &[n(0.0, 0.1, L(0)).with(&[L(1)]).by(DEAD), n(0.1, 0.3, C(3)).by(FALLS)],
                    &[n(0.0, 0.1, L(1)).with(&[L(2)]).by(DEAD), n(0.1, 0.3, C(4)).by(FALLS)],
                    &[n(0.0, 0.1, L(0)).with(&[L(1)]).by(DEAD), n(0.1, 0.3, C(2)).by(FALLS)],
                    &[n(0.0, 0.1, L(1)).with(&[L(2)]).by(DEAD), n(0.1, 0.3, C(3)).by(FALLS)],
                    &[n(0.0, 0.1, L(0)).with(&[L(3)]).by(DEAD), n(0.1, 0.4, C(1)).by(FALLS)],
                ],
            )
            .stays(&[
                n(2.6, 0.14, C(0)).with(&[H(1)]).by(DEAD),
                n(2.95, 0.14, C(1)).with(&[H(1)]).by(DEAD),
                n(3.3, 0.14, C(0)).with(&[H(1)]).by(DEAD),
                n(3.65, 0.35, C(-1)).by(GLUP),
            ]),
            // SEALED: paper is folded; three drops of hot wax, each deeper; up it goes; and down: it is the stamp; and
            // it peels off
            own(
                &[
                    n(-3.6, 0.45, T(2)).by(RUSTLES).db(-3.0),
                    n(-3.0, 0.3, C(2)).by(GLUP),
                    n(-2.6, 0.5, C(0)).by(GROWN),
                    n(-2.0, 0.3, C(1)).by(GLUP),
                    n(-1.0, 0.3, C(0)).by(GLUP),
                ],
                &[&[n(0.0, 1.0, L(0)).with(&[L(1), L(2), L(3), C(0)])]],
            )
            .stays(&[n(1.0, 0.3, C(0)).by(GROWN), n(1.35, 0.15, C(3)).by(STOP)]),
            // ORCA-STRA: something goes round the floe, twice; the fish is thrown; and they come up, one after the
            // other, each a call higher, like an orchestra that tunes; and one swims home, content
            own(
                &[
                    n(-3.8, 0.25, L(0)).db(-6.0),
                    n(-3.55, 0.6, L(2)).db(-5.0),
                    n(-2.8, 0.25, L(0)).db(-3.0),
                    n(-2.55, 0.45, L(2)).db(-2.0),
                    n(-2.1, 0.45, T(2)).by(GROWN),
                    n(-1.6, 0.2, L(0)),
                    n(-1.4, 0.35, L(2)),
                    n(-1.0, 0.15, L(0)).db(1.0),
                    n(-0.83, 0.15, L(2)).db(1.0),
                    n(-0.67, 0.12, L(0)).db(2.0),
                ],
                &[
                    &[n(0.0, 0.45, L(3)).with(&[L(0)]).by(CALLS)],
                    &[n(0.0, 0.45, L(4)).with(&[L(1)]).by(CALLS)],
                    &[n(0.0, 0.45, L(5)).with(&[L(2)]).by(CALLS)],
                    &[n(0.0, 0.8, L(6)).with(&[L(0), L(3)]).by(CALLS)],
                ],
            )
            .stays(&[n(2.5, 0.9, L(2)).by(SINGS), n(3.4, 0.5, L(0)).by(SINGS)]),
        ],
    ),
    row(
        "UKULELE",
        [
            // Surf's up: it hops; the board slaps down; the wave stands up, a strum a notch; it breaks on you; once
            // round in the air; and a crab walks off with it, tik tik tik tik
            own(
                &[
                    n(-4.0, 0.35, C(0)).by(RISES),
                    n(-3.5, 0.15, C(0)).with(&[C(1), C(2)]).by(DEAD),
                    n(-3.0, 0.45, C(0)).with(&[C(-1)]),
                    n(-2.5, 0.45, C(-1)).by(TREM).db(-6.0),
                    n(-2.0, 0.45, C(1)).with(&[C(0), C(-1)]),
                    n(-1.5, 0.45, C(0)).by(TREM).db(-3.0),
                    n(-1.0, 0.45, C(2)).with(&[C(1), C(0), C(-1)]),
                ],
                &[&[n(0.0, 0.9, C(3)).with(&[C(0), C(1), C(2)])]],
            )
            .stays(&[
                n(0.5, 0.3, C(1)).by(RISES),
                n(0.8, 0.4, C(3)).by(FALLS).slur(),
                n(2.6, 0.1, C(4)).by(STOP),
                n(2.85, 0.1, C(4)).by(STOP),
                n(3.1, 0.1, C(4)).by(STOP),
                n(3.35, 0.1, C(4)).by(STOP),
            ]),
            // FACEPALM: a palm tree grows; its crown is hauled back, creak, creak, creak; the flattest slap there is;
            // it greets you; and a coconut comes down on its own head
            own(
                &[
                    n(-4.0, 0.45, C(0)).by(GROWN),
                    n(-3.0, 0.4, H(0)).by(STRETCH),
                    n(-2.0, 0.4, H(2)).by(STRETCH),
                    n(-1.0, 0.4, H(4)).by(STRETCH),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(0)).with(&[C(1), C(2), C(3)]).by(DEAD),
                        n(0.12, 0.2, L(0)).by(DEAD),
                    ],
                    &[n(0.0, 0.2, L(1)).with(&[L(2)]).by(DEAD)],
                    &[n(0.0, 0.2, L(2)).with(&[L(3)]).by(DEAD)],
                ],
            )
            .act(&[
                n(1.9, 0.25, C(3)).by(CHIME),
                n(2.2, 0.4, C(4)).by(CHIME),
                n(3.0, 0.15, L(0)).by(DEAD),
                n(3.15, 0.5, L(0)).by(SAGS),
            ]),
            // FLOOR IS LAVA: it bubbles; hot, a plank less; hotter; and it jumps; on your head, and round and round;
            // and down; it goes black, tsss; and hot feet run home
            own(
                &[
                    n(-3.0, 0.45, L(0)).by(TREM).db(-6.0),
                    n(-2.5, 0.17, C(1)).by(DEAD),
                    n(-2.3, 0.5, L(1)).by(TREM).db(-4.0),
                    n(-1.75, 0.14, C(2)).by(DEAD),
                    n(-1.6, 0.55, L(0)).by(TREM).db(-2.0),
                    n(-1.0, 0.12, C(3)).by(DEAD),
                    n(-0.8, 0.28, C(1)).by(RISES),
                ],
                &[
                    &[
                        n(0.0, 0.3, C(5)).with(&[C(4), C(3)]),
                        n(0.33, 0.15, C(2)),
                        n(0.5, 0.15, C(3)),
                        n(0.65, 0.14, C(4)),
                        n(0.8, 0.14, C(5)),
                    ],
                    &[n(0.0, 0.6, C(2)).with(&[C(1), C(0)])],
                ],
            )
            .stays(&[
                n(1.9, 0.6, C(3)).by(HISSES),
                n(2.6, 0.1, C(4)).by(STOP).db(-3.0),
                n(2.75, 0.1, C(5)).by(STOP).db(-3.0),
                n(2.9, 0.1, C(4)).by(STOP).db(-3.0),
                n(3.05, 0.1, C(5)).by(STOP).db(-4.0),
                n(3.2, 0.1, C(4)).by(STOP).db(-5.0),
            ]),
            // HANG TEN: the tide goes out; one drop: plink; that was the wave; and then it comes, and comes, and hangs;
            // and breaks over everyone; it runs off; plink; and they all jump
            own(
                &[
                    n(-4.0, 0.7, C(2)).with(&[C(1), C(0)]).by(EBBS).db(-3.0),
                    n(-3.0, 0.2, T(0)).by(STOP),
                    n(-2.5, 0.45, L(0)).by(TREM).db(-8.0),
                    n(-2.0, 0.45, L(0)).by(TREM).db(-4.0),
                    n(-1.5, 0.45, L(0)).with(&[L(2)]).by(TREM).db(-1.0),
                    n(-1.0, 0.45, L(0)).with(&[L(1), L(2)]).by(TREM).db(2.0),
                ],
                &[
                    &[n(0.0, 0.45, C(3)).with(&[L(0), C(0), C(1), C(2)])],
                    &[n(0.0, 0.45, C(2)).with(&[L(0), C(0), C(1)])],
                    &[n(0.0, 0.45, C(1)).with(&[L(0), C(0)])],
                    &[n(0.0, 0.9, C(0)).with(&[L(0), C(1), C(2), C(3)])],
                ],
            )
            .stays(&[
                n(2.0, 0.7, C(3)).by(EBBS),
                n(3.0, 0.2, T(0)).by(STOP),
                n(3.25, 0.15, C(0)).with(&[C(1), C(2)]).by(DEAD),
            ])
            .band(&[(-3.2, -2.5, -20.0)]),
        ],
    ),
    row(
        "ACOUSTIC",
        [
            // Smash hit: knock, knock on the wood; one lazy strum; no; and it flies, whoosh, whoosh, whoosh; SMASH, all
            // out of tune; it twangs once more; and a mouse moves out of it on tiptoe
            own(
                &[
                    n(-3.5, 0.12, L(0)).by(DEAD),
                    n(-3.3, 0.12, L(0)).by(DEAD),
                    n(-3.0, 0.45, C(1)).with(&[L(0), L(2), C(0)]),
                    n(-2.5, 0.12, C(1)).with(&[C(0), C(2)]).by(DEAD),
                    n(-2.0, 0.45, L(0)).by(FALLS).db(-3.0),
                    n(-1.5, 0.45, L(1)).by(FALLS).db(-1.0),
                    n(-1.0, 0.45, L(2)).by(FALLS).db(1.0),
                ],
                &[&[
                    n(0.0, 0.1, L(0)).with(&[L(1), L(2)]).by(DEAD),
                    n(0.1, 0.45, H(1)).with(&[L(0), H(-6), C(0), C(2), H(10)]).by(NEAR),
                ]],
            )
            .stays(&[
                n(0.65, 0.6, H(6)).with(&[H(1)]).by(SAGS).db(-4.0),
                n(1.75, 0.12, T(2)).by(STOP),
                n(2.0, 0.12, T(1)).by(STOP),
                n(2.25, 0.12, T(2)).by(STOP),
                n(2.5, 0.12, T(1)).by(STOP),
                n(2.75, 0.12, T(0)).by(STOP),
                n(3.0, 0.12, T(1)).by(STOP),
                n(3.4, 0.12, L(0)).by(DEAD),
                n(3.6, 0.12, L(1)).by(DEAD),
            ]),
            // JUST TUNING: flat; still flat; still flat; ping, there goes the peg: clonk; it winds you up, creak,
            // creak, creak; pling; and you whirr round and round, and run down; tick
            own(
                &[
                    n(-3.5, 0.4, C(0)).by(SAGS),
                    n(-3.0, 0.4, C(0)).by(FLATTER),
                    n(-2.5, 0.4, C(0)).by(FLATTEST),
                    n(-2.0, 0.6, T(0)).by(CHIME),
                ],
                &[
                    &[n(0.0, 0.2, L(0)).with(&[T(0)]).by(DEAD)],
                    &[
                        n(0.0, 0.2, T(0)).by(NEAR),
                        n(0.25, 0.4, C(3)).by(TREM),
                        n(0.7, 0.4, C(2)).by(TREM),
                        n(1.1, 0.35, C(1)).by(TREM),
                    ],
                ],
            )
            .act(&[
                n(0.5, 0.4, C(0)).by(WOUND),
                n(1.0, 0.4, C(1)).by(WOUND),
                n(1.5, 0.4, C(2)).by(WOUND),
                n(3.55, 0.1, L(1)).by(DEAD),
                n(3.75, 0.2, T(0)).by(CHIME),
            ]),
            // WRONG PICK: three dull thumbs; a toothpick: ting; a pickaxe: clang; a pickup truck, and its horn; the
            // ball lands in its bed, the springs squeak, and it drives home; plop
            own(
                &[
                    n(-3.5, 0.15, C(-1)).by(THUMB),
                    n(-3.0, 0.15, C(-1)).by(THUMB),
                    n(-2.5, 0.15, C(-1)).with(&[C(0)]).by(THUMB),
                ],
                &[
                    &[n(0.0, 0.4, T(0)).by(CHIME)],
                    &[
                        n(0.0, 0.1, L(0)).by(DEAD),
                        n(0.1, 0.5, L(0)).with(&[L(2), L(3)]).by(NEAR),
                    ],
                    &[
                        n(0.0, 0.45, L(0)).with(&[L(2), L(3)]).by(RISES),
                        n(0.47, 0.12, C(3)).with(&[C(4)]).by(STOP),
                        n(0.65, 0.12, C(3)).with(&[C(4)]).by(STOP),
                    ],
                ],
            )
            .stays(&[
                n(2.85, 0.12, L(0)).with(&[L(1)]).by(DEAD),
                n(3.0, 0.14, C(3)).by(RISES),
                n(3.17, 0.4, L(0)).by(TREM_UP),
                n(3.62, 0.2, C(0)).by(STOP),
            ]),
            // LOST PICK: it is shaken: a rattle; a coin; a rattle, a rattle; a boing; a slap on its back; and out they
            // come, all of them, on everybody; one slides down from the sky; and there it is: a clean, full chord
            own(
                &[
                    n(-3.0, 0.2, L(0)).with(&[L(1), L(2)]).by(DEAD),
                    n(-2.75, 0.25, T(1)).by(CHIME),
                    n(-2.5, 0.2, L(0)).with(&[L(1), L(2)]).by(DEAD),
                    n(-2.0, 0.2, L(0)).with(&[L(1), L(2)]).by(DEAD),
                    n(-1.5, 0.45, C(1)).by(GROWN),
                    n(-1.0, 0.45, L(0)).with(&[L(3)]).by(DEAD).hard(),
                ],
                &[
                    &[n(0.0, 0.45, C(2)).with(&[C(0), C(1), C(3)]).by(RAKED)],
                    &[n(0.0, 0.45, C(1)).with(&[C(-1), C(0), C(2)]).by(RAKED)],
                    &[n(0.0, 0.45, C(0)).with(&[C(-2), C(-1), C(1)]).by(RAKED)],
                    &[n(0.0, 0.45, C(-1)).with(&[C(-2), C(0), C(1)]).by(RAKED)],
                ],
            )
            .stays(&[
                n(1.7, 0.3, C(4)).by(EBBS),
                n(2.05, 1.6, C(3)).with(&[L(0), L(2), C(0), C(1), C(2)]),
                n(2.55, 0.8, T(0)).by(CHIME),
            ]),
        ],
    ),
    row(
        "ELECTRIC",
        [
            // Wait for it: a bolt is caught: crack; tock, it sticks in you; the fuse fizzes, and it strolls away: chug,
            // chug, chug, chug; and never looks round: THUNDER; and it strolls on
            own(
                &[
                    n(-3.5, 0.2, C(3)).by(CAUGHT),
                    n(-2.5, 0.15, L(0)).by(DEAD).hard(),
                    n(-2.3, 1.75, C(3)).by(FIZZES).db(-9.0),
                    n(-2.0, 0.2, L(0)).by(PALM),
                    n(-1.5, 0.2, L(0)).by(PALM),
                    n(-1.0, 0.2, L(0)).by(PALM),
                    n(-0.72, 0.18, L(0)).by(PALM),
                ],
                &[
                    &[
                        n(0.0, 0.06, C(3)).by(DEAD),
                        n(0.06, 0.95, L(0)).with(&[L(2), L(3), L(5)]),
                    ],
                    &[n(0.0, 0.4, C(3)).with(&[C(5)]).by(STOP)],
                    &[n(0.0, 0.4, C(2)).with(&[C(4)]).by(STOP)],
                ],
            )
            .stays(&[
                n(2.0, 0.2, L(0)).by(PALM).db(-2.0),
                n(2.5, 0.2, L(0)).by(PALM).db(-3.0),
                n(3.0, 0.2, L(0)).by(PALM).db(-4.0),
                n(3.5, 0.2, L(0)).by(PALM).db(-5.0),
            ]),
            // DISTORTION: klonk, a pedal; the cable swung round, whup, whup; clack, it is in; one clean, sweet note;
            // and the very same note, as rude as it can be; you are a cube now, and try to roll: creak, clunk; plop
            own(
                &[
                    n(-3.0, 0.2, L(0)).with(&[L(2)]).by(PALM).hard(),
                    n(-2.5, 0.4, C(0)).by(FALLS),
                    n(-2.0, 0.4, C(0)).by(FALLS),
                    n(-1.0, 0.12, C(2)).by(DEAD).hard(),
                    n(-0.85, 0.34, C(3)).by(CHIME),
                ],
                &[&[n(0.0, 0.95, C(3)).with(&[C(0), L(3)]).by(FUZZ)]],
            )
            .act(&[
                n(1.1, 0.35, C(0)).by(WOUND),
                n(1.5, 0.15, L(0)).by(DEAD),
                n(2.1, 0.35, C(0)).by(WOUND),
                n(2.5, 0.15, L(0)).by(DEAD),
                n(3.25, 0.3, C(1)).by(GLUP),
            ]),
            // TAPPING: bzzt: one leg; bzzt: the other; a step, a step; tap, tap, tap, on everybody's head; its legs
            // are crossed; and it sits down, every string at once
            own(
                &[
                    n(-3.5, 0.3, C(0)).by(BZZT),
                    n(-3.0, 0.4, S(3)).by(BZZT),
                    n(-2.0, 0.4, C(1)).by(TAPPED),
                    n(-1.0, 0.4, C(2)).by(TAPPED),
                ],
                &[
                    &[n(0.0, 0.5, C(0)).by(TAPPED)],
                    &[n(0.0, 0.5, C(2)).by(TAPPED)],
                    &[n(0.0, 0.5, C(3)).by(TAPPED)],
                ],
            )
            .stays(&[
                n(2.5, 0.45, C(2)).by(WOBBLES),
                n(3.0, 0.9, L(0)).with(&[L(1), L(2), L(3), L(4)]).by(SAGS),
            ]),
            // GLASSES OFF: a step; a bigger one; one as big as a house; click; and nothing at all; two eyes that scream,
            // from one of you to the next; shut; and on again: clack; and one bored step
            own(
                &[
                    n(-4.0, 0.3, L(2)).by(PALM).db(-6.0),
                    n(-3.0, 0.35, L(1)).with(&[L(2)]).by(PALM).db(-3.0),
                    n(-2.0, 0.4, L(0)).with(&[L(2), L(3)]).by(PALM),
                    n(-1.5, 0.1, T(0)).by(DEAD),
                ],
                &[
                    &[n(0.0, 0.48, C(3)).with(&[H(11)]).by(SQUEALS)],
                    &[n(0.0, 0.48, C(4)).with(&[C(3)]).by(SQUEALS)],
                    &[n(0.0, 0.48, C(3)).with(&[H(11)]).by(SQUEALS)],
                    &[n(0.0, 0.9, C(5)).with(&[C(4)]).by(SQUEALS)],
                ],
            )
            .stays(&[
                n(2.25, 1.0, L(0)).by(TREM_UP).db(-3.0),
                n(3.4, 0.12, C(3)).by(DEAD).hard(),
                n(3.65, 0.2, L(0)).by(PALM).db(-3.0),
            ])
            .band(&[(-1.3, -0.5, OUT)]),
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
