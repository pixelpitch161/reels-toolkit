//! The bowed and the plucked strings.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{N, OUT, Row, n, own, row};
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
/// A bass with the bow: a note, one that slides up, one that comes out of nothing.
const BOW: &[Way] = &[Way::Tech(Technique::Arco)];
const BOW_UP: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(500.0)];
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
/// A nail drawn down a wound string: something hot goes out. A nail over every string: a hundred picks. Paper.
const HISSES: &[Way] = &[Way::Trem, Way::Pluck(Technique::Nails), Way::Slide(-1200.0)];
const RAKED: &[Way] = &[Way::Trem, Way::Pluck(Technique::Picked), Way::At(0.05)];
const RUSTLES: &[Way] = &[Way::Trem, Way::Pluck(Technique::Nails), Way::At(0.05)];
/// A bolt caught; a fuse; the rudest note there is.
const CAUGHT: &[Way] = &[Way::BendUp(200.0), Way::At(0.05)];
const FIZZES: &[Way] = &[Way::Trem, Way::At(0.05), Way::Slide(700.0)];
const FUZZ: &[Way] = &[Way::Trem, Way::Vibrato(50.0)];
/// A harmonic: a glint, a music box; one plucked close to the bridge: fat in a pan; a string plucked loose and wide: cheese.
const FLAGEOLET: &[Way] = &[Way::Tech(Technique::Harmonic(2))];
const SPITS: &[Way] = &[Way::Tech(Technique::Pizzicato), Way::Bow(0.05)];
const LOOSE: &[Way] = &[Way::Tech(Technique::Pizzicato), Way::Slide(-300.0)];
const ROCKS: &[Way] = &[Way::Tech(Technique::Pizzicato), Way::Wobble(150.0, 4.0)];
/// The peel of an orange, down the whole string and up again; something that browns; that slides off; a big spring that
/// comes out of a clock; a bird's two notes; an alarm clock.
const PEELS: &[Way] = &[Way::Slide(-1700.0), Way::Vibrato(40.0)];
const PEELS_BACK: &[Way] = &[Way::Slide(1700.0), Way::Hairpin(0.4, 1.0)];
const BROWNS: &[Way] = &[Way::Tech(Technique::Tremolo), Way::Slide(200.0), Way::Hairpin(0.3, 0.9)];
const SPRING_OUT: &[Way] = &[Way::Slide(900.0), Way::Wobble(200.0, 6.0)];
const RINGS: &[Way] = &[
    Way::Tech(Technique::Tremolo),
    Way::Wobble(170.0, 12.0),
    Way::Hairpin(0.4, 1.0),
];
const RUNS_DOWN: &[Way] = &[Way::Tech(Technique::Harmonic(2)), Way::Slide(-150.0)];
/// One stroke of a bow as long as the page: forwards, and back; phew.
const SWINGS: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(500.0), Way::Hairpin(0.1, 1.0)];
const SWINGS_BACK: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(-700.0), Way::Hairpin(1.0, 0.2)];
const PHEW: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Slide(-200.0),
    Way::Hairpin(0.8, 0.1),
];
/// It sticks to a sole; it slips on you; it is dizzy, slower and slower; a circus: um, and pa.
const STICKY: &[Way] = &[Way::Tech(Technique::Slap), Way::Slide(300.0)];
const SKIDS: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(1500.0), Way::Hairpin(0.5, 1.0)];
const DIZZY: &[Way] = &[
    Way::Tech(Technique::Arco),
    Way::Wobble(150.0, 4.0),
    Way::Hairpin(0.9, 0.3),
];
const ROLLED: &[Way] = &[Way::Roll];
/// A duster; it tickles; a fly; its lid; a coin that sticks up; a lever.
const BRUSHES: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Bow(0.3),
    Way::Hairpin(1.0, 0.2),
];
const TICKLES: &[Way] = &[
    Way::Tech(Technique::Tremolo),
    Way::Wobble(200.0, 4.0),
    Way::Hairpin(0.9, 0.3),
];
const FLY: &[Way] = &[Way::Tech(Technique::Tremolo), Way::Wobble(90.0, 2.0)];
const HOPS_UP: &[Way] = &[Way::Tech(Technique::Pizzicato), Way::Slide(500.0)];
const UP_AND_DOWN: &[Way] = &[Way::Tech(Technique::Arco), Way::Wobble(700.0, 1.1)];
/// Strings wound tighter: they squeak; one long lick; a letter that closes, a wet tail, chewing.
const WOUND_UP: &[Way] = &[Way::BendUp(200.0), Way::At(0.05)];
const LICKS: &[Way] = &[Way::Slide(1500.0), Way::Pluck(Technique::Nails)];
/// Something runs out like a bath; a string bent up at the bridge.
const SLURPS: &[Way] = &[Way::Trem, Way::Slide(-1700.0)];
const BENT_UP: &[Way] = &[Way::Slide(400.0), Way::At(0.05)];
/// What the endings of the ordinary attack of the VIOLIN share.
const VIOLIN_WIND: &[N] = &[n(-3.5, 1.2, C(1)).by(COMES), n(-1.0, 0.45, C(2)).by(RISES)];
/// What the endings of the ordinary attack of the VIOLA share.
const VIOLA_WIND: &[N] = &[
    n(-3.0, 0.15, C(2)).by(WOOD),
    n(-2.0, 0.15, C(0)).by(WOOD),
    n(-1.5, 0.95, C(1)).by(RISES),
];
/// What the endings of the ordinary attack of the OCTOBASS share.
const OCTOBASS_WIND: &[N] = &[
    n(-2.5, 0.15, C(1)).by(WOOD),
    n(-2.0, 0.15, C(2)).by(WOOD),
    n(-1.5, 0.15, C(3)).by(WOOD),
    n(-1.0, 0.15, C(4)).by(WOOD),
];
/// Something wet slides down a glass, very slowly.
const SLIDES_DOWN: &[Way] = &[Way::Trem, Way::Slide(-900.0), Way::Hairpin(0.8, 0.3)];
/// The mains: a hum that shakes, and does not let go.
const MAINS: &[Way] = &[Way::Trem, Way::Vibrato(40.0), Way::Hairpin(1.0, 0.6)];
/// A fin that comes nearer; a ball that goes round and round a hole; what it spits out.
const PROWLS: &[Way] = &[Way::Slide(100.0), Way::Hairpin(0.4, 1.0)];
const PAH: &[Way] = &[Way::Slide(-700.0), Way::Pluck(Technique::Thumb)];
/// What the endings of the ordinary attack of the UKULELE share.
const UKULELE_WIND: &[N] = &[
    n(-4.0, 0.35, C(0)).by(RISES),
    n(-3.5, 0.15, C(0)).with(&[C(1), C(2)]).by(DEAD),
    n(-3.0, 0.45, C(0)).with(&[C(-1)]),
    n(-2.5, 0.45, C(-1)).by(TREM).db(-6.0),
    n(-2.0, 0.45, C(1)).with(&[C(0), C(-1)]),
    n(-1.5, 0.45, C(0)).by(TREM).db(-3.0),
    n(-1.0, 0.45, C(2)).with(&[C(1), C(0), C(-1)]),
];
/// It purrs: it has found what it felt for; a wheel that rolls, faster and faster.
/// It purrs: it has found what it felt for; a wheel that rolls, faster and faster.
const GLIDES: &[Way] = &[Way::Tech(Technique::Arco), Way::Scoop(-200.0), Way::Vibrato(25.0)];
const ROLLS_ON: &[Way] = &[
    Way::Tech(Technique::Tremolo),
    Way::Slide(700.0),
    Way::Hairpin(0.15, 1.0),
];
/// A neck with strings that comes by: a strum that swells and is gone.
const COMES_BY: &[Way] = &[Way::Trem, Way::Slide(200.0), Way::Hairpin(0.15, 1.0)];
/// A spring that runs down: it whirrs, and falls.
const RUNS_OUT: &[Way] = &[Way::Trem, Way::Slide(-1200.0), Way::Hairpin(1.0, 0.15)];
/// Hair that has stood on end, and goes limp.
const LIMP: &[Way] = &[Way::Tech(Technique::Arco), Way::Slide(-900.0), Way::Hairpin(0.9, 0.2)];
/// What the endings of the ordinary attack of the CELLO share.
const CELLO_WIND: &[N] = &[
    n(-3.5, 0.12, C(3)).by(PIZZ),
    n(-3.35, 0.3, L(0)).by(CREAKS),
    n(-3.0, 0.45, L(1)).by(CREAKS),
    n(-2.5, 0.45, L(2)).by(CREAKS),
    n(-1.0, 0.18, L(0)).by(SNAP),
    n(-0.8, 0.28, C(3)).by(RISES).db(-6.0),
];

pub(super) const ROWS: [Row; 10] = [
    row(
        "VIOLIN",
        [
            // GUILLOTINE: the blade goes up on its rope, a last little pull; whack. The crack of what fell off, wet and big, and it
            // rocks, rocks, rocks, until it lies
            own(
                &[n(-3.5, 1.2, C(1)).by(COMES), n(-1.0, 0.45, C(2)).by(RISES)],
                &[&[n(0.0, 0.4, C(3)).with(&[C(1)]).by(HAMMERED)]],
            )
            .act(&[
                n(0.42, 0.2, C(-1)).with(&[C(0)]).by(SNAP).hard(),
                n(0.75, 0.3, C(0)).by(ROCKS).db(-2.0),
                n(1.1, 0.3, C(-1)).by(ROCKS).db(-4.0),
                n(1.45, 0.3, C(0)).by(ROCKS).db(-6.0),
                n(1.95, 0.1, C(3)).by(WOOD),
            ]),
            // PIZZICATO: a wire cuts cheese, a slice a note, up the chord; and up they go; and flop, flop, each has a slice on its
            // face, wet and wide; and it slides off; and off; and off
            own(
                &[
                    n(-3.5, 0.14, C(0)).by(PIZZ).hard(),
                    n(-3.0, 0.14, C(1)).by(PIZZ).hard(),
                    n(-2.5, 0.14, C(2)).by(PIZZ).hard(),
                    n(-2.0, 0.14, C(3)).by(PIZZ).hard(),
                    n(-1.5, 0.3, C(4)).by(PLUCKED_UP),
                    n(-1.0, 0.25, C(0)).by(LOOSE),
                    n(-0.7, 0.18, C(0)).by(LOOSE),
                ],
                &[
                    &[n(0.0, 0.4, L(0)).with(&[L(1), L(2)]).by(LOOSE)],
                    &[n(0.0, 0.4, L(1)).with(&[L(0), L(2)]).by(LOOSE)],
                    &[n(0.0, 0.5, L(0)).with(&[L(1), L(2), L(3)]).by(LOOSE)],
                ],
            )
            .stays(&[
                n(1.5, 0.3, C(2)).by(FALLS).db(-2.0),
                n(1.95, 0.3, C(1)).by(FALLS).db(-3.0),
                n(2.4, 0.4, C(0)).by(FALLS).db(-4.0),
            ]),
            // it takes the pan off its hook and lets the butter tremble, higher and hotter; three slaps, three pancakes; and what is
            // left in the pan browns, with a little crackle on every half beat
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
            .stays(&[
                n(1.0, 0.2, C(5)).by(BROWNS).db(-6.0),
                n(1.5, 0.2, C(5)).by(BROWNS).db(-6.0),
                n(2.6, 0.75, C(5)).by(BROWNS).db(-2.0),
                n(3.4, 0.15, T(0)).by(HAMMERED),
            ]),
            // SCREECH: a glint; knock, on the wood; you get a shiver, and a stubble; and it SCREECHES; and at every scrape your hair
            // stands on end: boing; and then it hangs, limp
            own(
                &[
                    n(-4.0, 0.15, C(-1)).by(PIZZ),
                    n(-3.0, 0.4, T(0)).by(FLAGEOLET),
                    n(-2.0, 0.14, L(0)).by(SNAP),
                    n(-1.5, 0.13, C(1)).by(SCRATCHES).db(-3.0),
                    n(-1.35, 0.2, C(4)).by(TREMBLES).db(-4.0),
                    n(-1.1, 0.58, C(1)).by(SCRATCHES),
                ],
                &[&[n(0.0, 0.3, C(4)).by(SCREECHES), n(0.31, 0.17, C(2)).by(HOPS_UP)]],
            )
            .stays(&[n(2.3, 0.45, C(3)).by(LIMP)])
            .band(&[(1.6, 3.4, -7.0)]),
        ],
    )
    .again(&[
        // an egg: crack; it fries; click, shut, sunny side up
        own(VIOLIN_WIND, &[&[n(0.0, 0.4, C(3)).with(&[C(1)]).by(HAMMERED)]]).act(&[
            n(0.45, 0.1, C(4)).by(WOOD).db(1.0),
            n(0.7, 0.08, T(2)).by(SPITS).db(-3.0),
            n(0.8, 0.08, T(0)).by(SPITS).db(-3.0),
            n(0.92, 0.08, T(3)).by(SPITS).db(-3.0),
            n(1.02, 0.08, T(1)).by(SPITS).db(-3.0),
            n(1.14, 0.08, T(2)).by(SPITS).db(-4.0),
            n(1.24, 0.08, T(0)).by(SPITS).db(-4.0),
            n(1.36, 0.08, T(3)).by(SPITS).db(-4.0),
            n(1.46, 0.08, T(1)).by(SPITS).db(-5.0),
            n(1.6, 0.08, T(2)).by(SPITS).db(-6.0),
            n(1.95, 0.1, C(3)).by(WOOD),
        ]),
        // an orange: its peel comes off, all of it in one, long and springy; and up it goes again; click
        own(VIOLIN_WIND, &[&[n(0.0, 0.4, C(3)).with(&[C(1)]).by(HAMMERED)]]).act(&[
            n(0.45, 1.15, T(1)).by(PEELS),
            n(1.62, 0.3, L(1)).by(PEELS_BACK).slur(),
            n(1.95, 0.1, C(3)).by(WOOD),
        ]),
    ]),
    row(
        "VIOLA",
        [
            // Counting rests: tick, tock; it hops on you, and goes on: tick; tock; tick tick; DING; and what comes out of a clock: its
            // spring; and thud, the weight
            own(VIOLA_WIND, &[&[n(0.0, 0.3, C(0)).by(PIZZ)]])
                .act(&[
                    n(1.0, 0.12, C(2)).by(WOOD),
                    n(2.0, 0.12, C(0)).by(WOOD),
                    n(2.5, 0.12, C(2)).by(WOOD),
                    n(3.0, 0.3, T(1)).by(SNAP).db(2.0),
                    n(3.33, 0.6, C(0)).by(SPRING_OUT).db(-1.0),
                ])
                .off(&[n(0.0, 0.2, L(0)).with(&[L(1)]).by(SNAP)]),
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
            // MELODY AT LAST: krrk, krrk, it is wound up; a lid springs open; and a music box, at last its tune, and what a tune, a note
            // more each time; and it runs down, slower, flatter; and before the last note: tock, the lid
            own(
                &[
                    n(-3.5, 0.09, C(3)).by(WOOD),
                    n(-3.38, 0.09, C(3)).by(WOOD),
                    n(-3.26, 0.09, C(3)).by(WOOD),
                    n(-3.0, 0.09, C(3)).by(WOOD),
                    n(-2.88, 0.09, C(3)).by(WOOD),
                    n(-2.76, 0.09, C(3)).by(WOOD),
                    n(-2.5, 0.14, C(2)).by(FLAGEOLET),
                    n(-2.35, 0.14, C(3)).by(FLAGEOLET),
                    n(-2.2, 0.14, C(4)).by(FLAGEOLET),
                    n(-2.05, 0.5, C(5)).by(FLAGEOLET),
                    n(-1.5, 0.3, C(4)).by(FLAGEOLET).db(-3.0),
                    n(-1.0, 0.4, C(5)).by(FLAGEOLET).db(-3.0),
                ],
                &[
                    &[
                        n(0.0, 0.4, S(11)).by(FLAGEOLET),
                        n(0.5, 0.2, S(12)).by(FLAGEOLET),
                        n(0.75, 0.2, S(13)).by(FLAGEOLET),
                    ],
                    &[
                        n(0.0, 0.3, S(14)).by(FLAGEOLET),
                        n(0.33, 0.2, S(13)).by(FLAGEOLET),
                        n(0.55, 0.2, S(12)).by(FLAGEOLET),
                        n(0.77, 0.2, S(11)).by(FLAGEOLET),
                    ],
                    &[
                        n(0.0, 0.22, S(12)).by(FLAGEOLET),
                        n(0.24, 0.2, S(11)).by(FLAGEOLET),
                        n(0.5, 0.2, S(10)).by(RUNS_DOWN),
                        n(0.75, 0.22, S(9)).by(RUNS_DOWN),
                    ],
                    &[n(0.0, 0.14, L(0)).with(&[L(1)]).by(WOOD)],
                ],
            )
            .band(&[(0.3, 3.0, -5.0)]),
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
    )
    .again(&[
        // a cuckoo clock: the ticks are small, and wood, and faster; and out it comes: two notes, and two notes; and pecks you
        own(VIOLA_WIND, &[&[n(0.0, 0.3, C(0)).by(PIZZ)]])
            .act(&[
                n(1.0, 0.1, C(3)).by(WOOD).db(-2.0),
                n(1.5, 0.1, C(2)).by(WOOD).db(-2.0),
                n(2.0, 0.1, C(3)).by(WOOD).db(-1.0),
                n(2.25, 0.1, C(2)).by(WOOD).db(-1.0),
                n(2.5, 0.1, C(3)).by(WOOD),
                n(2.75, 0.1, C(2)).by(WOOD),
                n(3.0, 0.1, C(3)).by(WOOD),
                n(3.3, 0.11, C(5)).by(PIZZ).db(1.0),
                n(3.42, 0.12, C(4)).by(PIZZ).db(1.0),
                n(3.55, 0.11, C(5)).by(PIZZ).db(1.0),
                n(3.67, 0.2, C(4)).by(PIZZ).db(1.0),
            ])
            .off(&[n(0.0, 0.14, C(3)).with(&[C(0)]).by(WOOD)]),
        // an alarm clock: thin ticks, tin, and faster; and it goes off, both its bells, louder and louder; clang, on your head; and
        // ding, ding, there go the bells
        own(VIOLA_WIND, &[&[n(0.0, 0.3, C(0)).by(PIZZ)]])
            .act(&[
                n(1.0, 0.1, T(0)).by(WOOD).db(-2.0),
                n(1.5, 0.1, T(1)).by(WOOD).db(-2.0),
                n(2.0, 0.1, T(0)).by(WOOD).db(-1.0),
                n(2.25, 0.1, T(1)).by(WOOD),
                n(2.5, 0.1, T(0)).by(WOOD),
                n(2.75, 0.1, T(1)).by(WOOD),
                n(3.1, 0.86, T(2)).with(&[T(1)]).by(RINGS).db(2.0),
            ])
            .off(&[
                n(0.0, 0.3, T(0)).with(&[C(0), C(2)]).by(SNAP).db(2.0),
                n(0.5, 0.3, T(1)).by(FLAGEOLET),
                n(0.85, 0.3, T(2)).by(FLAGEOLET),
            ]),
    ]),
    row(
        "CELLO",
        [
            // Harpoon, an apple: a string is tuned; the bow is drawn, creak, creak; twang; it comes; thock, it quivers in the apple on your
            // head; plip; a worm looks out, squeak; squeak-squeak; it gnaws; and off goes the charge
            own(
                CELLO_WIND,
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
            // TAKE A BOW: a plank, a bow; a plank, a bow; it turns round, and the thing on its back comes round with it, nearer; wood on
            // glass; phew, says the one who ducked; and it turns back: and there it is again, from the other side
            own(
                &[
                    n(-4.0, 0.2, C(2)).by(STAC),
                    n(-3.75, 0.5, C(0)).with(&[C(1)]).by(SOFT),
                    n(-3.0, 0.2, C(2)).by(STAC),
                    n(-2.75, 0.5, C(0)).with(&[C(-1)]).by(SOFT),
                    n(-2.0, 0.4, C(1)).by(SAGS),
                    n(-1.0, 0.48, L(0)).by(SWINGS),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(3)).with(&[C(0), L(0)]).by(WOOD),
                        n(0.15, 0.4, L(3)).by(SNAP),
                    ],
                    &[n(0.0, 0.5, L(3)).with(&[L(2)]).by(SWINGS_BACK)],
                ],
            )
            .act(&[
                n(0.75, 0.35, C(2)).by(PHEW),
                n(3.1, 0.35, C(2)).by(PHEW).db(-2.0),
                n(3.55, 0.2, C(-1)).by(PIZZ),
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
    )
    .again(&[
        // ... a melon: a wet splash; plop, one half for a hat; thud, the other; and the worm spits out the pips, one, two, three; and
        // when the charge goes off: pop, hat and arrow
        own(
            CELLO_WIND,
            &[&[n(0.0, 0.12, L(1)).with(&[C(1)]).by(SNAP), n(0.13, 0.5, C(2)).by(SMOKE)]],
        )
        .act(&[
            n(0.7, 0.2, C(2)).by(LOOSE),
            n(0.95, 0.2, L(0)).with(&[L(1)]).by(WOOD).db(-1.0),
            n(2.0, 0.12, C(4)).by(PIZZ).db(-2.0),
            n(2.5, 0.12, C(4)).by(PIZZ).db(-2.0),
            n(3.0, 0.12, C(5)).by(PIZZ).db(-2.0),
        ])
        .off(&[n(0.0, 0.2, C(3)).by(PLUCKED_UP)])
        .band(&[(-2.0, -1.0, -20.0)]),
        // ... a pineapple: the splash is higher; clack, a slice on the rim; plop, the little umbrella; plip, the cherry; and it is
        // drunk up, a long slurp, and one, and one, and there is always less in the glass
        own(
            CELLO_WIND,
            &[&[n(0.0, 0.12, L(2)).with(&[C(2)]).by(SNAP), n(0.13, 0.5, C(4)).by(SMOKE)]],
        )
        .act(&[
            n(0.6, 0.15, C(3)).by(WOOD),
            n(1.0, 0.2, C(3)).by(LOOSE).db(-2.0),
            n(1.32, 0.12, C(5)).by(PIZZ).db(-1.0),
            n(2.0, 0.44, C(0)).by(GROWS),
            n(2.5, 0.44, C(1)).by(GROWS),
            n(3.0, 0.44, C(2)).by(GROWS),
        ])
        .off(&[n(0.0, 0.2, C(4)).by(PLUCKED_UP)])
        .band(&[(-2.0, -1.0, -20.0)]),
    ]),
    row(
        "CONTRABASS",
        [
            // a foot in a slipper: three steps on tiptoe, each with its squeak; puff; and the slipper stays on your head: pop; two
            // bare toes feel about for it: tap, tap; and it has it on again: aah
            own(
                &[
                    n(-3.0, 0.3, C(-1)).by(PIZZ).db(-5.0),
                    n(-2.84, 0.12, T(1)).by(SQUEAKS).db(-9.0),
                    n(-2.0, 0.3, C(-1)).by(PIZZ).db(-4.0),
                    n(-1.84, 0.12, T(1)).by(SQUEAKS).db(-8.0),
                    n(-1.0, 0.2, C(-1)).by(PIZZ).db(-3.0),
                    n(-0.8, 0.12, T(1)).by(SQUEAKS).db(-7.0),
                ],
                &[&[n(0.0, 0.3, C(0)).with(&[L(0)]).by(PIZZ), n(0.16, 0.2, T(1)).by(SQUEAKS)]],
            )
            .act(&[
                n(0.85, 0.12, C(2)).by(POPS),
                n(1.75, 0.12, C(3)).by(PIZZ).db(-2.0),
                n(2.15, 0.12, C(4)).by(PIZZ).db(-2.0),
                n(2.65, 0.8, L(0)).by(GLIDES).db(-1.0),
            ])
            .alone(&[
                n(2.05, 0.12, C(3)).by(PIZZ).db(-2.0),
                n(2.3, 0.12, C(4)).by(PIZZ).db(-2.0),
                n(2.65, 0.8, L(0)).by(GLIDES).db(-1.0),
            ])
            .under(-5.0),
            // SLAP BASS: a trunk comes out of the hole; it takes your measure, tick, tick, and swings round; slap; slap, slap, slap,
            // a little higher each; a braces' twang; bonk; and a whimper
            own(
                &[
                    n(-4.0, 0.45, C(0)).by(BOW_UP),
                    n(-2.0, 0.14, C(2)).by(PIZZ).db(-2.0),
                    n(-1.5, 0.14, C(3)).by(PIZZ).db(-2.0),
                    n(-1.0, 0.45, C(2)).by(BOW_UP),
                ],
                &[&[n(0.0, 0.3, C(2)).by(SLAP)], &[n(0.0, 0.3, C(3)).by(SNAP)]],
            )
            .stays(&[
                n(1.0, 0.15, C(2)).by(SLAP),
                n(1.5, 0.15, C(3)).by(SLAP),
                n(2.0, 0.15, C(4)).by(SLAP),
                n(2.32, 0.22, C(3)).by(SNAP).hard(),
                n(2.75, 0.2, L(0)).with(&[L(1)]).by(DEAD).db(1.0),
                n(2.97, 0.6, C(3)).by(FALLS).db(-5.0),
            ]),
            // BIG TOP: a circus gallop, um-pa, um-pa; careful; careful, says the elephant; up; and round it goes on your head, um-pa,
            // um-pa; squeak, on one leg; nothing; boom; and a flourish
            own(
                &[
                    n(-4.0, 0.2, L(0)).by(PIZZ),
                    n(-3.75, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    n(-3.5, 0.2, L(2)).by(PIZZ),
                    n(-3.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    n(-3.0, 0.2, L(0)).by(PIZZ),
                    n(-2.75, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    n(-2.5, 0.2, L(2)).by(PIZZ),
                    n(-2.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    n(-2.0, 0.6, C(1)).by(CREAKS),
                    n(-1.0, 0.3, S(1)).by(CREAKS),
                    n(-0.7, 0.18, C(0)).by(BOW_UP),
                ],
                &[
                    &[
                        n(0.0, 0.2, L(0)).with(&[C(1)]).by(SLAP),
                        n(0.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    ],
                    &[
                        n(0.0, 0.2, L(2)).with(&[C(2)]).by(SLAP),
                        n(0.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    ],
                    &[
                        n(0.0, 0.2, L(0)).with(&[C(1)]).by(SLAP),
                        n(0.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    ],
                    &[
                        n(0.0, 0.2, L(2)).with(&[C(2)]).by(SLAP),
                        n(0.25, 0.15, C(1)).with(&[C(2)]).by(STOP),
                    ],
                ],
            )
            .stays(&[
                n(2.0, 0.4, C(3)).by(BOW_UP),
                n(2.5, 0.4, L(0)).with(&[L(1)]).by(SLAP).db(1.0),
                n(3.0, 0.8, C(3)).with(&[L(0), C(0), C(1), C(2)]).by(ROLLED),
            ])
            .alone(&[
                n(0.55, 0.2, L(0)).by(PIZZ),
                n(2.0, 0.4, C(3)).by(BOW_UP),
                n(2.5, 0.4, L(0)).with(&[L(1)]).by(SLAP).db(1.0),
                n(3.0, 0.8, C(3)).with(&[L(0), C(0), C(1), C(2)]).by(ROLLED),
            ]),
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
    )
    .again(&[
        // barefoot: boom; boom; boom; and the biggest on you. You stick to the sole, and come off the page with it, slowly; it
        // shakes you, and shakes you; plop
        own(
            &[
                n(-3.0, 0.6, L(0)).by(PIZZ).db(-2.0),
                n(-2.0, 0.6, L(0)).with(&[L(1)]).by(PIZZ).db(-1.0),
                n(-1.0, 0.45, L(0)).with(&[L(1)]).by(PIZZ),
            ],
            &[&[n(0.0, 0.7, L(1)).by(SLAP)]],
        )
        .act(&[
            n(0.8, 0.45, C(0)).by(STICKY),
            n(1.28, 0.48, C(1)).by(DIZZY),
            n(1.8, 0.48, C(1)).by(DIZZY).db(-1.0),
            n(2.7, 0.15, C(-1)).by(POPS),
        ])
        .alone(&[
            n(0.5, 0.15, C(3)).by(PIZZ).db(-2.0),
            n(2.05, 0.15, C(4)).by(PIZZ).db(-3.0),
            n(2.5, 0.15, C(3)).by(PIZZ).db(-4.0),
            n(3.0, 0.15, C(4)).by(PIZZ).db(-5.0),
        ]),
        // a roller skate is lying about: the foot steps on it, and rolls, faster and faster; clack; up flies the foot; and
        // somewhere out of the picture somebody very big sits down; the skate rolls to and fro, and away
        own(
            &[n(-3.5, 0.15, C(0)).by(SNAP).db(-3.0), n(-3.0, 2.4, C(0)).by(ROLLS_ON)],
            &[&[n(0.0, 0.1, C(2)).by(SNAP), n(0.12, 0.45, C(0)).by(SKIDS)]],
        )
        .stays(&[
            n(0.8, 0.45, L(0)).with(&[L(1), L(2)]).by(SLAP).db(2.0),
            n(1.3, 0.1, C(3)).by(WOOD).db(-3.0),
            n(1.5, 0.45, C(0)).by(TREMBLES).db(-5.0),
            n(2.0, 0.45, C(1)).by(TREMBLES).db(-7.0),
            n(2.5, 0.45, C(0)).by(TREMBLES).db(-8.0),
            n(3.0, 0.7, C(1)).by(SMOKE).db(-8.0),
        ]),
    ]),
    row(
        "OCTOBASS",
        [
            // Lever punch: click by click it is drawn; POW, a glove; a long spring goes out with you, and comes back; bonk, your own;
            // the whole arm folds up, trrr, and it has its glove on its own nose; and it swings, and swings. With you gone it only
            // swings
            own(OCTOBASS_WIND, &[&[n(0.0, 0.5, L(0)).with(&[L(2)]).by(SNAP)]])
                .act(&[
                    n(0.5, 0.45, C(0)).by(ROCKS).db(-4.0),
                    n(1.0, 0.15, L(1)).by(PIZZ),
                    n(1.16, 0.06, C(4)).by(WOOD),
                    n(1.22, 0.06, C(3)).by(WOOD),
                    n(1.28, 0.06, C(2)).by(WOOD),
                    n(1.34, 0.06, C(1)).by(WOOD),
                    n(1.45, 0.15, L(2)).by(PIZZ).db(-2.0),
                    n(2.0, 0.9, C(0)).by(ROCKS).db(-6.0),
                    n(3.0, 0.9, C(0)).by(ROCKS).db(-9.0),
                ])
                .alone(&[
                    n(0.5, 0.45, C(0)).by(ROCKS).db(-4.0),
                    n(2.05, 0.9, C(0)).by(ROCKS).db(-6.0),
                    n(3.0, 0.9, C(0)).by(ROCKS).db(-9.0),
                ]),
            // FOOT PEDAL: a dustbin; bong, somebody looks out; bong, a bit further; and he comes all the way up, and down; the lid:
            // BONG; and he has a look: bonk; and again: bonk; and again: bonk
            own(
                &[
                    n(-3.5, 0.3, C(2)).by(SNAP),
                    n(-3.0, 0.25, C(1)).by(HOPS_UP),
                    n(-2.0, 0.25, C(2)).by(HOPS_UP),
                    n(-1.0, 0.45, C(3)).by(UP_AND_DOWN),
                ],
                &[&[n(0.0, 0.12, C(2)).by(WOOD), n(0.13, 0.7, C(2)).by(BOING)]],
            )
            .act(&[
                n(0.95, 0.15, C(0)).with(&[L(0)]).by(WOOD),
                n(1.95, 0.15, C(0)).with(&[L(0)]).by(WOOD).db(-1.0),
                n(2.95, 0.15, C(0)).with(&[L(0)]).by(WOOD).db(-2.0),
            ])
            .alone(&[n(2.2, 0.3, C(2)).by(HOPS_UP).db(-2.0)]),
            // JACKPOT: a one-armed bandit: thud, full of coins; its arm: krrk; click, a cherry; click, a cherry; tick, tick, tick, slower;
            // and a cherry! A coin on every head, a step higher each; and all the others; and one that is late: ting
            own(
                &[
                    n(-3.5, 0.2, L(0)).by(SNAP).hard(),
                    n(-3.35, 0.12, T(0)).by(PIZZ).db(-4.0),
                    n(-3.0, 0.1, S(6)).by(WOOD),
                    n(-2.88, 0.1, S(5)).by(WOOD),
                    n(-2.76, 0.1, S(4)).by(WOOD),
                    n(-2.64, 0.1, S(3)).by(WOOD),
                    n(-2.0, 0.2, C(2)).by(SNAP),
                    n(-1.5, 0.2, C(2)).by(SNAP),
                    n(-1.3, 0.08, C(3)).by(WOOD),
                    n(-1.18, 0.08, C(3)).by(WOOD),
                    n(-1.02, 0.08, C(3)).by(WOOD),
                    n(-0.82, 0.08, C(3)).by(WOOD),
                    n(-0.65, 0.14, C(2)).by(SNAP).hard(),
                ],
                &[
                    &[n(0.0, 0.4, S(0)).with(&[T(1)]).by(SNAP)],
                    &[n(0.0, 0.4, S(1)).with(&[T(0)]).by(SNAP)],
                    &[n(0.0, 0.4, S(2)).with(&[T(1)]).by(SNAP)],
                    &[n(0.0, 0.4, S(3)).with(&[T(0)]).by(SNAP)],
                    &[n(0.0, 0.4, S(4)).with(&[T(1)]).by(SNAP)],
                    &[n(0.0, 0.4, S(5)).with(&[T(0)]).by(SNAP)],
                    &[n(0.0, 0.4, S(6)).with(&[T(1)]).by(SNAP)],
                ],
            )
            .stays(&[
                n(2.2, 0.1, T(2)).by(PIZZ),
                n(2.35, 0.1, T(0)).by(PIZZ),
                n(2.65, 0.1, T(3)).by(PIZZ).db(-1.0),
                n(2.8, 0.1, T(1)).by(PIZZ).db(-2.0),
                n(3.15, 0.1, T(2)).by(PIZZ).db(-3.0),
                n(3.5, 0.1, T(0)).by(PIZZ).db(-3.0),
            ]),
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
    )
    .again(&[
        // a feather duster on the lever: a soft puff; it tickles; a breath is drawn, and a bigger one; and it SNEEZES; click, the
        // arm comes to be looked at: plucked; plink, its last feather; and click, click, click, home; it has the hiccups
        own(
            OCTOBASS_WIND,
            &[&[
                n(0.0, 0.2, C(2)).with(&[C(3), C(4)]).by(BRUSHES),
                n(0.21, 0.27, C(4)).by(TICKLES),
            ]],
        )
        .act(&[
            n(0.5, 0.35, C(2)).by(RISES).db(-5.0),
            n(1.0, 0.42, C(3)).by(RISES).db(-3.0),
            n(1.5, 0.3, L(0)).with(&[L(1)]).by(SNAP).db(4.0).hard(),
            n(1.84, 0.35, C(1)).by(BRUSHES).db(-4.0),
            n(2.2, 0.12, C(2)).by(WOOD).db(-3.0),
            n(2.45, 0.15, T(1)).by(PIZZ).db(-1.0),
            n(2.88, 0.1, C(3)).by(WOOD).db(-2.0),
            n(3.0, 0.1, T(3)).by(PIZZ).db(-3.0),
            n(3.12, 0.1, C(2)).by(WOOD).db(-3.0),
            n(3.4, 0.12, C(1)).by(WOOD).db(-4.0),
        ])
        .alone(&[
            n(0.5, 0.7, C(3)).by(TICKLES),
            n(1.25, 0.7, C(4)).by(TICKLES).db(-2.0),
            n(3.0, 0.15, T(1)).by(PIZZ),
        ])
        .under(-6.0),
        // a fly; it stops; SLAP, a swatter, flat; and nothing; and the fly, quite content; and it clicks home
        own(
            &[
                n(-3.5, 0.9, T(1)).by(FLY).db(-6.0),
                n(-2.5, 0.12, C(1)).by(WOOD),
                n(-2.35, 0.3, T(2)).by(FLY).db(-6.0),
                n(-2.0, 0.12, C(2)).by(WOOD),
                n(-1.85, 0.3, T(1)).by(FLY).db(-6.0),
                n(-1.5, 0.12, C(3)).by(WOOD),
                n(-1.0, 0.12, C(4)).by(WOOD),
            ],
            &[&[n(0.0, 0.14, L(1)).with(&[C(0), C(2)]).by(SNAP)]],
        )
        .stays(&[
            n(0.75, 1.0, T(1)).by(FLY).db(-2.0),
            n(2.5, 0.12, C(3)).by(WOOD).db(-1.0),
            n(2.8, 0.12, C(2)).by(WOOD).db(-2.0),
            n(3.1, 0.12, C(1)).by(WOOD).db(-3.0),
            n(3.4, 0.12, C(0)).by(WOOD).db(-4.0),
        ]),
    ]),
    row(
        "HARP",
        [
            // Glissando, and what a seal can do. It slides on its belly, every string, faster and faster; slap, a wet tail on glass,
            // and the ice cracks up; and round you go, and round, and round, one string, slower and slower
            own(
                &[
                    n(-4.0, 0.3, L(0)).by(GROWN).db(-4.0),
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
                    n(0.39, 0.2, T(0)).by(NEAR),
                ]],
            )
            .stays(&[
                n(0.62, 0.1, C(2)).by(NEAR),
                n(0.76, 0.1, C(2)).by(NEAR),
                n(0.92, 0.1, C(2)).by(NEAR),
                n(1.1, 0.12, C(2)).by(NEAR),
                n(1.3, 0.14, C(2)).by(NEAR).db(-1.0),
                n(1.53, 0.16, C(2)).by(NEAR).db(-1.0),
                n(1.8, 0.2, C(2)).by(NEAR).db(-2.0),
                n(2.1, 0.24, C(2)).by(NEAR).db(-2.0),
                n(2.45, 0.3, C(2)).by(NEAR).db(-3.0),
                n(2.87, 0.4, C(2)).by(NEAR).db(-4.0),
            ]),
            // HARP SEAL: it slides over; five strings: ting ting ting ting ting; and a lullaby, a note a stroke, so soft; it blows a
            // bubble; the bubble bursts, and five herrings fly, squeaking, each higher; pling, one string is left; and it unwinds, all
            // the way down: flop
            own(
                &[
                    n(-4.0, 0.3, L(0)).by(GROWN).db(-3.0),
                    n(-3.0, 0.09, C(0)).by(STOP),
                    n(-2.9, 0.09, C(1)).by(STOP),
                    n(-2.8, 0.09, C(2)).by(STOP),
                    n(-2.7, 0.09, C(3)).by(STOP),
                    n(-2.6, 0.09, C(4)).by(STOP),
                    n(-2.5, 0.48, S(4)).by(SINGS).db(-2.0),
                    n(-2.0, 0.48, S(2)).by(SINGS).db(-2.0),
                    n(-1.5, 0.48, S(1)).by(SINGS).db(-2.0),
                    n(-1.0, 0.48, S(2)).by(SINGS).db(-2.0),
                ],
                &[
                    &[
                        n(0.0, 0.12, L(2)).with(&[L(3)]).by(DEAD),
                        n(0.13, 0.3, C(2)).by(WOUND_UP),
                    ],
                    &[n(0.0, 0.12, L(1)).with(&[L(2)]).by(DEAD), n(0.13, 0.3, C(1)).by(DEAD)],
                    &[
                        n(0.0, 0.12, L(2)).with(&[L(3)]).by(DEAD),
                        n(0.13, 0.3, C(3)).by(WOUND_UP),
                    ],
                    &[n(0.0, 0.12, L(1)).with(&[L(2)]).by(DEAD), n(0.13, 0.3, C(1)).by(DEAD)],
                    &[
                        n(0.0, 0.12, L(2)).with(&[L(3)]).by(DEAD),
                        n(0.13, 0.3, C(4)).by(WOUND_UP),
                    ],
                ],
            )
            .stays(&[
                n(2.5, 0.4, T(0)).by(CHIME),
                n(2.95, 0.12, S(7)).by(STOP),
                n(3.08, 0.12, S(5)).by(STOP),
                n(3.21, 0.12, S(3)).by(STOP),
                n(3.34, 0.12, S(1)).by(STOP),
                n(3.47, 0.12, S(-1)).by(STOP),
                n(3.62, 0.25, L(0)).with(&[L(1)]).by(DEAD),
            ]),
            // SEALED: paper, over all of you; a corner, a scoop; one long, wet lick; clap, shut; plop, hot wax; and it whistles down from
            // up there, belly first; SPLAT; clap, clap; SLAP, with its tail; and it chews; the letter lands; and is torn open
            own(
                &[
                    n(-4.0, 0.4, T(2)).by(RUSTLES).db(-3.0),
                    n(-3.5, 0.4, T(1)).by(RUSTLES).db(-3.0),
                    n(-2.5, 0.35, C(0)).by(GROWN),
                    n(-2.0, 0.45, L(1)).by(LICKS),
                    n(-1.5, 0.14, C(1)).with(&[C(2), C(3)]).by(DEAD).hard(),
                    n(-1.0, 0.3, C(0)).by(GLUP),
                    n(-0.7, 0.18, T(1)).by(EBBS),
                ],
                &[&[n(0.0, 0.9, L(0)).with(&[L(1), L(2), L(3), C(0)])]],
            )
            .stays(&[
                n(1.0, 0.12, C(1)).with(&[C(2)]).by(DEAD),
                n(1.2, 0.12, C(1)).with(&[C(2)]).by(DEAD),
                n(1.5, 0.2, L(1)).with(&[L(2), L(3)]).by(DEAD).hard(),
                n(2.0, 0.14, C(0)).by(DEAD),
                n(2.25, 0.14, C(-1)).by(DEAD),
                n(2.5, 0.14, C(0)).by(DEAD),
                n(3.0, 0.14, L(1)).with(&[L(2)]).by(DEAD),
                n(3.5, 0.4, T(1)).by(RUSTLES).db(2.0),
            ]),
            // ORCA-STRA: something goes round the floe, and round; the fish is thrown; and they come up, one after the other, each a call
            // higher, like an orchestra that tunes; a splash; and one goes round and round with it, and throws it: up, and down; hap
            own(
                &[
                    n(-4.0, 0.25, L(0)).db(-6.0),
                    n(-3.75, 0.6, L(2)).db(-5.0),
                    n(-3.0, 0.25, L(0)).db(-3.0),
                    n(-2.75, 0.55, L(2)).db(-2.0),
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
            .stays(&[
                n(1.6, 0.3, L(1)).with(&[L(2)]).by(DEAD),
                n(2.05, 0.2, S(2)),
                n(2.25, 0.2, S(3)),
                n(2.45, 0.2, S(4)),
                n(2.65, 0.2, S(3)).db(-1.0),
                n(2.85, 0.2, S(2)).db(-1.0),
                n(3.05, 0.3, C(2)).by(GROWN),
                n(3.35, 0.3, C(5)).by(EBBS).slur(),
                n(3.7, 0.15, T(0)).by(CHIME),
            ]),
        ],
    )
    .again(&[
        // curling: four rings of ice; the stone glides; two brooms: scratch-scratch, scratch-scratch, quicker; KNOCK, stone on stone; and away
        // you glide; a seal claps, and claps, and claps; and back it slides
        own(
            &[
                n(-3.5, 0.45, C(1)).by(CHIME),
                n(-3.0, 0.45, C(2)).by(CHIME),
                n(-2.5, 0.45, C(3)).by(CHIME),
                n(-2.0, 0.28, C(4)).by(CHIME),
                n(-1.7, 0.12, C(0)).by(RUSTLES),
                n(-1.5, 0.12, C(1)).by(RUSTLES),
                n(-1.3, 0.12, C(0)).by(RUSTLES),
                n(-1.12, 0.1, C(1)).by(RUSTLES),
                n(-0.95, 0.1, C(0)).by(RUSTLES),
                n(-0.8, 0.1, C(1)).by(RUSTLES),
                n(-0.67, 0.08, C(0)).by(RUSTLES),
            ],
            &[&[
                n(0.0, 0.16, L(0)).with(&[L(1), L(2)]).by(DEAD),
                n(0.17, 0.75, C(1)).by(SINKS),
            ]],
        )
        .stays(&[
            n(1.0, 0.12, C(1)).with(&[C(2), C(3)]).by(DEAD).hard(),
            n(1.5, 0.12, C(1)).with(&[C(2), C(3)]).by(DEAD).hard(),
            n(2.0, 0.12, C(1)).with(&[C(2), C(3)]).by(DEAD).hard(),
            n(2.5, 0.5, C(2)).by(GROWN).db(-1.0),
        ]),
        // up goes its ball, and up; bonk, on its own head; boing: a salmon; SLAP, a wet one; SLAP, from the other side; SLAP; it flaps about; and
        // gulp: gone
        own(
            &[
                n(-4.0, 0.3, L(0)).by(GROWN).db(-4.0),
                n(-3.0, 0.3, C(0)).by(GROWN).db(-3.0),
                n(-2.0, 0.8, C(1)).by(GROWN),
                n(-1.0, 0.14, L(0)).with(&[L(1)]).by(DEAD).hard(),
                n(-0.82, 0.24, C(2)).by(BOING).db(-2.0),
            ],
            &[&[n(0.0, 0.16, C(3)).with(&[C(4)]).by(DEAD)]],
        )
        .act(&[
            n(0.5, 0.16, C(-1)).with(&[L(1)]).by(DEAD).hard(),
            n(1.0, 0.16, C(4)).with(&[C(3)]).by(DEAD).hard(),
            n(1.25, 0.1, C(2)).by(DEAD).db(-4.0),
            n(1.4, 0.1, C(1)).by(DEAD).db(-5.0),
            n(1.55, 0.1, C(2)).by(DEAD).db(-6.0),
            n(1.88, 0.45, C(1)).by(GLUP),
        ])
        .alone(&[n(2.05, 0.45, C(1)).by(GLUP)]),
    ]),
    row(
        "UKULELE",
        [
            // POGO STICK: ... and the flamingo stands on one leg: one plucked chord, a run up on tiptoe, boing, boing; and it slides
            // away under its own feet
            own(
                UKULELE_WIND,
                &[&[
                    n(0.0, 0.12, C(3)).with(&[C(0), C(1), C(2)]),
                    n(0.14, 0.45, C(0)).by(TREM_UP),
                ]],
            )
            .act(&[
                n(1.0, 0.2, C(1)).by(BOING),
                n(1.5, 0.2, C(0)).by(BOING).db(-1.0),
                n(2.0, 0.12, C(1)).by(BOING).db(-2.0),
                n(2.15, 1.5, C(4)).by(SLIDES_DOWN),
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
                    n(-4.0, 0.15, C(0)).by(DEAD),
                    n(-3.5, 0.15, C(1)).by(DEAD),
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
            // HANG TEN: a little wave runs up the beach; and the sea goes out, like a bath, and further; they look about: plink; plink;
            // pling, a shell; blip: that was the wave? It grumbles, louder; feet; and then it comes, as high as the page, on everyone;
            // tonk, an old boot; and blip: and they all jump
            own(
                &[
                    n(-4.0, 0.4, C(2)).with(&[C(1), C(0)]).by(GROWN).db(-3.0),
                    n(-3.5, 0.95, C(3)).by(SLURPS),
                    n(-2.4, 0.1, C(4)).by(STOP).db(-4.0),
                    n(-2.2, 0.1, C(3)).by(STOP).db(-4.0),
                    n(-2.0, 0.15, T(1)).by(CHIME),
                    n(-1.5, 0.14, T(0)).by(STOP),
                    n(-1.0, 0.48, L(0)).with(&[L(1), L(2)]).by(TREM).db(2.0),
                ],
                &[
                    &[n(0.0, 0.45, C(3)).with(&[L(0), C(0), C(1), C(2)])],
                    &[n(0.0, 0.45, C(2)).with(&[L(0), C(0), C(1)])],
                    &[n(0.0, 0.45, C(1)).with(&[L(0), C(0)])],
                    &[n(0.0, 0.9, C(0)).with(&[L(0), C(1), C(2), C(3)])],
                ],
            )
            .stays(&[
                n(2.5, 0.2, L(0)).with(&[L(1)]).by(DEAD),
                n(3.4, 0.14, T(0)).by(STOP),
                n(3.55, 0.25, T(1)).with(&[T(3)]).by(WOUND_UP),
            ])
            .band(&[(-2.6, -1.0, -20.0)]),
        ],
    )
    .again(&[
        // a thief: the chord is gone in a sack, a few steps on the tips of its toes; and there the sack comes down again
        own(UKULELE_WIND, &[&[n(0.0, 0.45, C(3)).with(&[C(0), C(1), C(2)])]])
            .act(&[
                n(0.5, 0.25, C(0)).with(&[C(1), C(2)]).by(DEAD).hard(),
                n(0.8, 0.15, S(4)),
                n(0.97, 0.15, S(5)),
                n(1.14, 0.15, S(4)),
                n(1.31, 0.15, S(2)),
                n(1.48, 0.25, S(7)),
                n(2.0, 0.2, C(-1)).with(&[C(0), C(1)]).by(DEAD).hard(),
                n(2.45, 0.3, C(1)).by(RISES),
            ])
            .alone(&[
                n(2.05, 0.2, C(-1)).with(&[C(0), C(1)]).by(DEAD).hard(),
                n(2.45, 0.3, C(1)).by(RISES),
            ]),
        // a castle: a dead strum, and it is built string by string; a flourish for the king; the bridge trembles and all of it
        // comes down
        own(
            UKULELE_WIND,
            &[&[
                n(0.0, 0.2, C(-1)).with(&[C(0), C(1)]).by(DEAD),
                n(0.22, 0.1, C(1)),
                n(0.36, 0.1, C(2)),
                n(0.5, 0.15, C(3)),
            ]],
        )
        .act(&[
            n(0.75, 0.1, C(3)),
            n(0.87, 0.1, C(3)),
            n(0.99, 0.25, C(4)).with(&[C(3)]),
            n(2.05, 0.42, C(2)).by(TREM).db(-3.0),
            n(2.5, 0.5, C(3)).with(&[C(0), C(1), C(2)]).by(FALLS),
        ]),
    ]),
    row(
        "ACOUSTIC",
        [
            // Smash hit: knock, knock on the wood; one lazy strum; no; and it flies, whoosh, whoosh, whoosh; SMASH, all out of tune;
            // and what is left of it goes round you like a hoop, twice, a strum each time its neck comes by; and falls in two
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
                n(1.0, 0.5, C(0)).with(&[C(1), C(2)]).by(COMES_BY).db(-3.0),
                n(1.5, 0.38, C(1)).with(&[C(2), C(3)]).by(COMES_BY).db(-2.0),
                n(1.88, 0.36, C(0)).with(&[C(1), C(2)]).by(COMES_BY).db(-2.0),
                n(2.24, 0.38, C(1)).with(&[C(2), C(3)]).by(COMES_BY).db(-2.0),
                n(2.62, 0.45, C(0)).with(&[C(1), C(2)]).by(COMES_BY).db(-4.0),
                n(3.15, 0.12, L(0)).by(DEAD),
                n(3.32, 0.12, L(1)).by(DEAD),
            ]),
            // JUST TUNING: a peg is turned, and turned, and turned; ting: that will do; and then it winds you up: krrk, pop; krrk, pop;
            // krrk, pop; and lets go: you whirr, and run down; and a little wheel rolls off
            own(
                &[
                    n(-3.5, 0.4, H(0)).by(WOUND),
                    n(-3.0, 0.4, H(2)).by(WOUND),
                    n(-2.5, 0.4, H(4)).by(WOUND),
                    n(-2.0, 0.6, T(0)).by(CHIME),
                ],
                &[
                    &[n(0.0, 0.1, L(0)).with(&[L(1)]).by(DEAD), n(0.12, 0.2, C(0)).by(STOP)],
                    &[
                        n(0.0, 0.2, T(0)).by(NEAR),
                        n(0.25, 0.4, C(3)).by(TREM),
                        n(0.7, 0.4, C(2)).by(TREM),
                        n(1.1, 0.35, C(1)).by(TREM),
                    ],
                ],
            )
            .act(&[
                n(0.5, 0.25, C(0)).by(WOUND),
                n(0.78, 0.1, T(1)).by(STOP),
                n(1.0, 0.25, C(1)).by(WOUND),
                n(1.28, 0.1, T(2)).by(STOP),
                n(1.5, 0.25, C(2)).by(WOUND),
                n(1.78, 0.1, T(3)).by(STOP),
                n(2.0, 1.4, C(3)).by(RUNS_OUT),
                n(3.55, 0.4, C(3)).by(COIN_FAST).db(-3.0),
            ])
            .alone(&[
                n(0.4, 0.14, T(3)).by(STOP),
                n(0.54, 0.14, T(1)).by(STOP),
                n(0.68, 0.14, T(2)).by(STOP),
                n(0.82, 0.12, T(0)).by(STOP),
                n(2.05, 0.4, C(3)).by(COIN),
                n(2.5, 0.7, C(3)).by(COIN_FAST),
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
    )
    .again(&[
        // the second time it is a trampoline: BOING, on every string it has; boing, higher; boing; and you are back on your mat;
        // and the guitar slides home on one string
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
            &[&[n(0.0, 0.9, L(0)).with(&[L(1), L(2), C(0), C(1)]).by(BOING)]],
        )
        .stays(&[
            n(1.0, 0.7, L(1)).with(&[L(2), C(0), C(2)]).by(BOING).db(-1.0),
            n(2.0, 0.45, L(0)).with(&[L(1), C(0)]).by(BOING).db(-3.0),
            n(2.5, 0.95, C(3)).by(SLIDES_DOWN).db(-7.0),
            n(3.0, 0.15, L(0)).by(DEAD).db(-1.0),
        ]),
        // the third time it is an axe: a block of wood is put under you; CHOP, on its belly, no string at all; a creak, it comes
        // out; two halves of you rock, tock, tock; a hop, and clap, shut again; and a plaster: tick
        own(
            &[
                n(-3.5, 0.12, L(0)).by(DEAD),
                n(-3.3, 0.12, L(0)).by(DEAD),
                n(-3.0, 0.45, C(1)).with(&[L(0), L(2), C(0)]),
                n(-2.5, 0.12, C(1)).with(&[C(0), C(2)]).by(DEAD),
                n(-2.0, 0.35, L(0)).by(FALLS).db(-3.0),
                n(-1.62, 0.1, L(0)).with(&[L(1)]).by(DEAD).db(1.0),
                n(-1.48, 0.42, L(1)).by(FALLS).db(-1.0),
                n(-1.0, 0.45, L(2)).by(FALLS).db(1.0),
            ],
            &[&[n(0.0, 0.14, L(0)).with(&[L(1), L(2), C(0)]).by(DEAD)]],
        )
        .act(&[
            n(0.5, 0.45, C(0)).by(WOUND),
            n(1.2, 0.12, C(1)).by(DEAD).db(-2.0),
            n(1.6, 0.12, C(0)).by(DEAD).db(-4.0),
            n(1.95, 0.12, C(1)).by(DEAD).db(-6.0),
            n(2.55, 0.2, C(2)).by(RISES).db(-5.0),
            n(2.9, 0.14, L(0)).with(&[C(0), C(2)]).by(DEAD).db(1.0),
            n(3.2, 0.1, T(2)).by(STOP),
        ])
        .alone(&[
            n(2.05, 0.12, C(1)).by(DEAD).db(-4.0),
            n(2.4, 0.12, C(0)).by(DEAD).db(-6.0),
        ]),
    ]),
    row(
        "ELECTRIC",
        [
            // Wait for it: a bolt is caught: crack; tock, it sticks in you; the fuse fizzes, and it strolls away: chug, chug, chug,
            // chug; and never looks round: THUNDER; and on it strolls: a cool note; and a cool note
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
            .stays(&[n(1.0, 0.35, C(2)).by(SMEAR), n(2.0, 0.6, C(0)).db(-1.0)]),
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
            // TAPPING: it has two bolts for legs, and shoes: clack; clack; clack; clack, up it gets; a toe on your one shoulder; and on the
            // table; a toe on the other; and on the table; and on the first again; its legs slide apart, and apart; thud, on your head; and
            // a very high ow
            own(
                &[
                    n(-3.5, 0.12, C(0)).by(TAPPED).hard(),
                    n(-3.0, 0.12, C(1)).by(TAPPED).hard(),
                    n(-2.0, 0.12, C(0)).by(TAPPED).hard(),
                    n(-1.0, 0.12, C(2)).by(TAPPED).hard(),
                ],
                &[
                    &[n(0.0, 0.3, C(5)).by(TAPPED)],
                    &[n(0.0, 0.3, C(4)).with(&[C(6)]).by(TAPPED)],
                    &[n(0.0, 0.25, C(3)).with(&[C(5)]).by(TAPPED)],
                    &[
                        n(0.0, 0.2, L(0)).with(&[L(1), L(2)]).by(DEAD),
                        n(0.22, 0.4, T(0)).by(SQUEALS),
                    ],
                ],
            )
            .stays(&[
                n(0.5, 0.12, C(0)).by(TAPPED),
                n(1.5, 0.12, C(0)).by(TAPPED),
                n(2.25, 0.12, C(1)).by(TAPPED),
                n(2.5, 0.45, C(2)).with(&[C(0)]).by(BENT_UP),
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
                    &[n(0.0, 0.48, C(4)).with(&[H(11)]).by(SQUEALS)],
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
    )
    .again(&[
        // jump leads: snap, snap, two clips; the red lead; the black lead; clack: it bites; and THEN, with the mains in it; it
        // shakes, and shakes you; one buzz more for each of the others; clack, clack, the clips let go
        own(
            &[
                n(-3.0, 0.1, T(1)).by(STOP),
                n(-2.5, 0.1, T(0)).by(STOP),
                n(-2.0, 0.42, C(0)).by(RISES).db(-2.0),
                n(-1.5, 0.42, C(-1)).by(RISES).db(-2.0),
                n(-1.0, 0.12, C(1)).with(&[C(0)]).by(DEAD).hard(),
            ],
            &[
                &[
                    n(0.0, 0.06, C(2)).by(DEAD),
                    n(0.06, 0.9, L(0)).with(&[L(2), L(3)]).by(FUZZ),
                ],
                &[n(0.0, 0.4, C(3)).with(&[C(2)]).by(FUZZ)],
                &[n(0.0, 0.4, C(4)).with(&[C(3)]).by(FUZZ)],
            ],
        )
        .act(&[
            n(1.05, 1.3, L(0)).by(MAINS).db(-2.0),
            n(2.45, 0.09, C(3)).with(&[C(2)]).by(DEAD).hard(),
            n(2.6, 0.09, C(2)).with(&[C(1)]).by(DEAD).hard(),
        ]),
        // a bolt sticks to its head; and one more; and the lightning lies down in folds, a note up the scale each; there: shades
        // for everybody; and all nod to a lazy riff, off the beat; it does look, once
        own(
            &[
                n(-3.0, 0.15, C(3)).by(CAUGHT),
                n(-2.5, 0.15, C(4)).by(CAUGHT),
                n(-2.0, 0.42, S(0)),
                n(-1.5, 0.42, S(2)),
                n(-1.0, 0.3, S(4)),
                n(-0.65, 0.13, S(5)),
            ],
            &[
                &[n(0.0, 0.85, C(0)).with(&[L(0), C(1), C(2), C(3)])],
                &[n(0.0, 0.35, C(2)).with(&[C(1), C(3)]).by(STOP)],
                &[n(0.0, 0.35, C(3)).with(&[C(2), C(4)]).by(STOP)],
            ],
        )
        .stays(&[
            n(0.5, 0.22, S(4)),
            n(0.78, 0.2, S(2)),
            n(1.05, 0.4, S(0)),
            n(1.55, 0.35, C(1)).by(EBBS).db(-1.0),
            n(2.05, 0.2, S(0)),
            n(2.3, 0.2, S(2)),
            n(2.55, 0.4, S(4)).by(SMEAR),
            n(3.05, 0.2, S(2)),
            n(3.3, 0.55, S(0)),
        ]),
    ]),
    row(
        "BASS GUITAR",
        [
            // Pick toss, and it is a shark's fin: two low notes, a semitone apart; again; and faster; and faster; SNAP; it chews; it
            // chews; pah: it spits you out; and down it goes
            own(
                &[
                    n(-4.0, 0.4, L(0)).by(SLAP).db(-3.0),
                    n(-3.5, 0.4, H(-11)).by(PROWLS).db(-3.0),
                    n(-3.0, 0.4, L(0)).by(SLAP).db(-2.0),
                    n(-2.5, 0.2, H(-11)).by(PROWLS).db(-2.0),
                    n(-2.2, 0.2, L(0)).by(SLAP).db(-2.0),
                    n(-1.9, 0.16, H(-11)).by(PROWLS).db(-1.0),
                    n(-1.65, 0.16, L(0)).by(SLAP).db(-1.0),
                    n(-1.42, 0.14, H(-11)).by(PROWLS),
                    n(-1.22, 0.14, L(0)).by(SLAP),
                    n(-1.04, 0.12, H(-11)).by(PROWLS),
                    n(-0.88, 0.12, L(0)).by(SLAP),
                    n(-0.72, 0.12, H(-11)).by(PROWLS),
                ],
                &[&[n(0.0, 0.3, L(0)).with(&[L(1)]).by(SLAP)]],
            )
            .act(&[
                n(0.5, 0.2, L(0)).with(&[L(1)]).by(DEAD).hard(),
                n(1.0, 0.2, L(0)).with(&[L(1)]).by(DEAD).hard(),
                n(1.45, 0.3, C(2)).by(PAH),
                n(2.1, 0.8, C(1)).by(SINKS).db(-3.0),
            ])
            .alone(&[n(2.1, 0.8, C(1)).by(SINKS).db(-3.0)]),
            // FRET SLIDE: planks, planks, pins, and a hollow knock: you are one of them; it rolls down the lane, strike; a head comes
            // down on the planks; a stamp, and the last pin falls over
            own(
                &[
                    n(-3.5, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.14, C(1)).by(DEAD),
                    n(-2.5, 0.14, C(2)).by(DEAD),
                    n(-2.1, 0.09, L(0)).with(&[C(0)]).by(PALM),
                    n(-2.0, 0.24, C(3)).by(POPS),
                    n(-1.5, 0.95, C(0)).by(GROWS),
                ],
                &[&[n(0.0, 0.17, C(3)).by(POPS), n(0.18, 0.7, C(1)).by(SMEAR)]],
            )
            .stays(&[
                n(1.18, 0.12, L(0)).with(&[C(0)]).by(PALM).db(-5.0),
                n(2.25, 0.2, C(-1)).by(SLAP),
                n(2.67, 0.3, C(4)).by(POPS),
            ]),
            // HEADSTOCK SWING: a bat; a miss, a miss; and it is out of the park, and flies; thwup, somebody caught it, in leather; pff, the
            // dust
            own(
                &[
                    n(-4.0, 0.14, C(0)).by(DEAD),
                    n(-3.0, 0.5, C(2)).by(FALLS),
                    n(-2.0, 0.5, C(2)).by(FALLS),
                    n(-1.0, 0.45, C(0)).by(RISES),
                ],
                &[&[n(0.0, 0.14, C(4)).by(SLAP), n(0.15, 1.0, C(-1)).with(&[C(1), C(2)])]],
            )
            .stays(&[
                n(1.2, 0.75, C(4)).by(FALLS).db(-3.0),
                n(2.0, 0.2, L(0)).with(&[L(1)]).by(DEAD).db(1.0).hard(),
                n(2.25, 0.3, L(0)).by(PALM).db(-9.0),
            ]),
            // SLINGSHOT: stretched, a bit more, a bit more; it flies; snap; swish, swish; boing
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(SLAP),
                    n(-3.0, 0.45, H(0)).by(STRETCH),
                    n(-2.5, 0.45, H(1)).by(STRETCH),
                    n(-2.0, 0.45, H(2)).by(STRETCH),
                    n(-1.5, 0.95, H(3)).by(STRETCH),
                ],
                &[&[n(0.0, 0.8, L(0)).with(&[C(1)]).by(POPS)]],
            )
            .stays(&[
                n(2.0, 0.2, C(3)).by(POPS),
                n(2.5, 0.4, C(2)).by(RISES),
                n(3.0, 0.4, C(3)).by(FALLS),
                n(3.5, 0.5, C(1)).by(BOING),
            ]),
        ],
    )
    .again(&[
        // ... red cups: six of them are set down, tock tock tock, each on the last; a dry snap; tock, once on the page; and plop, into
        // the cup, low and hollow and wet, and the others rattle; and out you hop
        own(
            &[
                n(-3.6, 0.1, C(1)).by(DEAD),
                n(-3.46, 0.1, C(2)).by(DEAD),
                n(-3.32, 0.1, C(3)).by(DEAD),
                n(-3.18, 0.1, C(4)).by(DEAD),
                n(-3.04, 0.1, C(5)).by(DEAD),
                n(-2.9, 0.1, C(6)).by(DEAD),
                n(-2.5, 0.3, C(4)).by(CHIME),
                n(-1.75, 0.3, C(3)).by(CHIME).db(-1.0),
                n(-1.0, 0.3, C(4)).by(CHIME),
            ],
            &[&[n(0.0, 0.12, C(2)).with(&[C(0)]).by(DEAD)]],
        )
        .act(&[
            n(0.45, 0.1, C(3)).by(DEAD),
            n(1.0, 0.3, L(0)).by(GLUP).db(1.0),
            n(1.2, 0.07, C(4)).by(DEAD).db(-6.0),
            n(1.32, 0.07, C(3)).by(DEAD).db(-7.0),
            n(1.45, 0.07, C(4)).by(DEAD).db(-8.0),
            n(2.5, 0.3, C(2)).by(RISES).db(-1.0),
        ]),
        // a wheel of fortune: a slap, and it turns: tick-tick-tick; tick, tick; tick; tick; and tick; and a little flourish
        own(
            &[
                n(-4.0, 0.3, C(1)).by(POPS).db(-2.0),
                n(-3.5, 0.3, C(2)).by(POPS).db(-1.0),
                n(-3.0, 0.3, C(3)).by(POPS),
                n(-2.5, 0.3, C(4)).by(CHIME),
                n(-1.75, 0.3, C(3)).by(CHIME).db(-1.0),
                n(-1.0, 0.3, C(4)).by(CHIME),
            ],
            &[&[
                n(0.0, 0.15, C(0)).with(&[C(2)]).by(SLAP),
                n(0.16, 0.07, C(4)).by(DEAD),
                n(0.27, 0.07, C(4)).by(DEAD),
            ]],
        )
        .act(&[
            n(0.4, 0.07, C(4)).by(DEAD),
            n(0.54, 0.07, C(3)).by(DEAD),
            n(0.7, 0.07, C(4)).by(DEAD),
            n(0.88, 0.07, C(3)).by(DEAD),
            n(1.08, 0.07, C(4)).by(DEAD),
            n(1.32, 0.07, C(3)).by(DEAD),
            n(1.62, 0.07, C(4)).by(DEAD),
            n(2.0, 0.08, C(3)).by(DEAD),
            n(2.45, 0.1, C(2)).by(DEAD).hard(),
            n(2.65, 0.1, C(2)),
            n(2.78, 0.1, C(3)).slur(),
            n(2.91, 0.5, C(4)).with(&[C(2), C(3)]).by(POPS),
        ]),
    ]),
];
