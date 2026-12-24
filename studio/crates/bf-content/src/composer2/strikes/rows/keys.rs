//! The keys, the turntables and the voice.

use bf_sound::voice::engine2::play::{Mute, Register, Technique};

use super::P::{C, H, L, S, T};
use super::ways::{BOING, FALLS, RISES, STAC, STOP};
use super::{N, OUT, Row, n, own, row};
use crate::composer2::idiom::{Set, Way};

/// A piano: the pedal down, the hand on the strings, a string plucked inside.
const RINGS: &[Way] = &[Way::Pedal(1.0)];
const HAND: &[Way] = &[Way::Mute(Mute::Muted), Way::Stop];
/// An organ: a breath of flutes, the box opening; pipes; a cork's flute; a toy train's two; a small bell; and by stops.
const BREATHS: &[Way] = &[Way::Stops(Set::Soft), Way::Box];
const PIPES: &[Way] = &[Way::Stops(Set::Principal)];
const CORK: &[Way] = &[Way::Stops(Set::Flutes), Way::Stop];
const TOOT: &[Way] = &[Way::Stops(Set::Flutes)];
const BELL: &[Way] = &[Way::Stops(Set::Flutes), Way::Coupler, Way::Staccato];
const STRINGS: &[Way] = &[Way::Stops(Set::Strings)];
const CHORUS: &[Way] = &[Way::Stops(Set::Chorus)];
const TRUMPET: &[Way] = &[Way::Stops(Set::Trumpet)];
const GRAND: &[Way] = &[Way::Stops(Set::Grand)];
const FULL: &[Way] = &[Way::Stops(Set::Full)];
/// An accordion: in, out, shaken, only its air; its lowest reeds, one reed that quacks, all of them.
const DRAWN: &[Way] = &[Way::Reg(Register::Two), Way::Hairpin(0.2, 1.0)];
const PRESSED: &[Way] = &[Way::Reg(Register::Two), Way::Hairpin(1.0, 0.3)];
const SHAKEN: &[Way] = &[Way::Reg(Register::Master), Way::Tech(Technique::Tremolo)];
const FLUTTERS: &[Way] = &[Way::Reg(Register::One), Way::Tech(Technique::Tremolo)];
const AIR: &[Way] = &[Way::Tech(Technique::AirTone)];
const CHOMP: &[Way] = &[Way::Reg(Register::Low), Way::Staccato];
const BURP: &[Way] = &[Way::Reg(Register::Low), Way::Slide(-200.0)];
const BUTTONS: &[Way] = &[Way::Reg(Register::Bass), Way::Staccato];
const ALL: &[Way] = &[Way::Reg(Register::Master)];
/// A balloon let go: all over the room, down and down.
const BALLOON: &[Way] = &[
    Way::Reg(Register::One),
    Way::Slide(-1200.0),
    Way::Wobble(120.0, 7.0),
    Way::Hairpin(1.0, 0.2),
];
/// The record under a hand (`bf_content::fighters::turntables`): pushed and pulled, chirped, cut to pieces, scribbled,
/// torn in two, thrown forward, wound back.
const BABY: &[Way] = &[Way::Tongue(Technique::Breath)];
const CHIRP: &[Way] = &[Way::Tech(Technique::Slap)];
const CHOPS: &[Way] = &[Way::Tech(Technique::Flutter)];
const SCRIBBLE: &[Way] = &[Way::Tech(Technique::Shake)];
const TEAR: &[Way] = &[Way::Tech(Technique::Growl)];
const FORWARD: &[Way] = &[Way::Tech(Technique::KeyClick)];
const BACK: &[Way] = &[Way::Tech(Technique::BrushSweep)];
/// A voice, and never a word: humming, in the head, sliding down in it, the vocal fry.
const HUMS: &[Way] = &[Way::Tech(Technique::Hum)];
const WHEE: &[Way] = &[
    Way::Tech(Technique::Falsetto),
    Way::Slide(-900.0),
    Way::Hairpin(0.5, 1.0),
];
const SQUEAL: &[Way] = &[Way::Tech(Technique::Falsetto), Way::Vowel(1.0), Way::Hairpin(0.2, 0.9)];
const THUD: &[Way] = &[
    Way::Tongue(Technique::BackTongue),
    Way::Tech(Technique::Growl),
    Way::Stop,
];
/// The patches of a computer that does everything with its pointer (`bf_content::fighters::synth`): the click, always
/// the same; the same click as big as a house; what jumps out of the water; the mouse shaken; an old screen's whistle.
const CLICK: &[Way] = &[Way::Tech(Technique::KeyClick)];
const HUGE: &[Way] = &[Way::Tech(Technique::Slap)];
const PLOP: &[Way] = &[Way::Tech(Technique::Pop)];
const RATTLE: &[Way] = &[Way::Tech(Technique::Shake)];
const WHISTLES: &[Way] = &[Way::Tech(Technique::WhistleTone)];
const GOES_OUT: &[Way] = &[
    Way::Tech(Technique::WhistleTone),
    Way::Slide(-2400.0),
    Way::Hairpin(1.0, 0.1),
];
/// Its fat saw, pulled: up at you; flat; wide; tall; up a little, down a little; and jelly.
const ZOOMS: &[Way] = &[Way::Slide(2400.0), Way::Hairpin(0.3, 1.0)];
const SQUASHED: &[Way] = &[Way::Slide(-700.0), Way::Hairpin(1.0, 0.2)];
const WIDE: &[Way] = &[Way::Slide(-1200.0)];
const TALL: &[Way] = &[Way::Slide(1200.0)];
const JELLY: &[Way] = &[Way::Wobble(120.0, 4.0)];
/// A piano: a string that is not one of its own: a rope, a spring; a jaw that gets tired; and that high, clean key.
const ROPE: &[Way] = &[Way::Tech(Technique::Plucked), Way::Mute(Mute::Muted)];
const TWANG: &[Way] = &[Way::Tech(Technique::Plucked)];
/// An organ: wind without a chord; stone on stone; a gulp; a drop; a small flute that asks, and one that has a fright.
const WIND: &[Way] = &[Way::Stops(Set::Flutes), Way::Slide(-700.0), Way::Hairpin(1.0, 0.1)];
const STONE: &[Way] = &[Way::Stops(Set::Trumpet), Way::Staccato];
const GULPS: &[Way] = &[Way::Stops(Set::Flutes), Way::Slide(300.0), Way::Staccato];
const SMALLEST: &[Way] = &[Way::Stops(Set::Flutes), Way::Stop];
const ASKS: &[Way] = &[Way::Stops(Set::Flutes), Way::Slide(200.0)];
const TEARS_OFF: &[Way] = &[Way::Stops(Set::Flutes), Way::Coupler, Way::Slide(1200.0)];
const UP_AND_GONE: &[Way] = &[Way::Stops(Set::Flutes), Way::Slide(1900.0), Way::Hairpin(1.0, 0.05)];
const HOLLOW: &[Way] = &[Way::Stops(Set::Flutes), Way::Hairpin(0.6, 0.6)];
/// An accordion: paper wings; spat out; wiped; its wrong chord, and it wheezes; hee, and haw.
const SPITS: &[Way] = &[Way::Reg(Register::One), Way::Slide(900.0), Way::Staccato];
const WIPES: &[Way] = &[Way::Reg(Register::Two), Way::Slide(-300.0), Way::Hairpin(0.4, 1.0)];
const WHEEZES: &[Way] = &[Way::Reg(Register::Master), Way::Slide(-100.0), Way::Hairpin(1.0, 0.1)];
const HEE_HAW: &[Way] = &[Way::Reg(Register::Musette), Way::Hairpin(0.4, 1.0)];
const BREATHES_IN: &[Way] = &[Way::Tech(Technique::AirTone), Way::Hairpin(0.1, 1.0)];
const RATTLED: &[Way] = &[Way::Reg(Register::One), Way::Stop];
const UNWINDS: &[Way] = &[Way::Reg(Register::One), Way::Slide(-900.0), Way::Hairpin(0.8, 0.1)];
/// A microphone, and not a word: scratched; a cork; a frog in it, that croaks; a finger on wet glass; rubber; a gulp; a bubble.
const SCRATCH: &[Way] = &[Way::Tech(Technique::Fry), Way::Stop];
const CORKED: &[Way] = &[
    Way::Tongue(Technique::BackTongue),
    Way::Tech(Technique::Falsetto),
    Way::Vowel(0.0),
    Way::Slide(700.0),
    Way::Staccato,
];
const CROAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Vowel(0.0), Way::Staccato];
const WET: &[Way] = &[
    Way::Tongue(Technique::BackTongue),
    Way::Tech(Technique::AirTone),
    Way::Stop,
];
const RUBBER: &[Way] = &[
    Way::Tech(Technique::Falsetto),
    Way::Vowel(0.0),
    Way::Slide(200.0),
    Way::Hairpin(0.4, 0.9),
];
const REELED: &[Way] = &[Way::Tech(Technique::Hum), Way::Slide(-700.0)];
const GULPED: &[Way] = &[Way::Tech(Technique::Hum), Way::Slide(-500.0), Way::Staccato];
const BUBBLE: &[Way] = &[Way::Tech(Technique::Hum), Way::Hairpin(0.1, 1.0)];
const FLY: &[Way] = &[Way::Tech(Technique::Hum), Way::Wobble(150.0, 9.0)];
const CRUNCHES: &[Way] = &[Way::Tech(Technique::Fry), Way::Staccato];
const SPAT: &[Way] = &[
    Way::Tech(Technique::Falsetto),
    Way::Vowel(0.0),
    Way::Slide(900.0),
    Way::Hairpin(1.0, 0.3),
];
/// Three of them sway, and hum; a coconut; a comb.
const SWAYS: &[Way] = &[Way::Tech(Technique::Hum), Way::Staccato];
const TONK: &[Way] = &[Way::Tongue(Technique::BackTongue), Way::Vowel(0.0), Way::Stop];
const COMB: &[Way] = &[Way::Tech(Technique::AirTone), Way::Slide(500.0), Way::Hairpin(0.4, 1.0)];
/// Up on a mountain, on one dark vowel: low; and high; and the other side of the valley; ice; and the whole slope.
const VALLEY: &[Way] = &[Way::Vowel(0.0)];
const PEAK: &[Way] = &[Way::Tech(Technique::Falsetto), Way::Vowel(0.0)];
const ECHO: &[Way] = &[Way::Tech(Technique::Hum), Way::Hairpin(0.6, 0.2)];
const SLOPE: &[Way] = &[Way::Tech(Technique::Growl), Way::Vowel(0.0), Way::Hairpin(0.1, 1.0)];
const SNOW: &[Way] = &[Way::Tech(Technique::Hum), Way::Hairpin(1.0, 0.2)];
/// It lifts one end; a tambourine, no more; three heads that hum as one; what sits on top of the snow.
const RISES_IN: &[Way] = &[Way::Reg(Register::Two), Way::Slide(500.0), Way::Hairpin(0.3, 0.9)];
const JINGLES: &[Way] = &[
    Way::Reg(Register::One),
    Way::Tech(Technique::Tremolo),
    Way::Hairpin(1.0, 0.1),
];
const HUM_CHORD: &[Way] = &[
    Way::Tongue(Technique::BackTongue),
    Way::Vowel(0.0),
    Way::Hairpin(1.0, 0.2),
];
const DINGS: &[Way] = &[Way::Tech(Technique::Falsetto), Way::Vowel(0.0), Way::Hairpin(1.0, 0.05)];
/// What the endings of the ordinary attack of the ORGAN share.
const ORGAN_WIND: &[N] = &[
    n(-4.0, 0.7, C(0)).with(&[C(1)]).by(BREATHS),
    n(-3.0, 0.7, C(0)).with(&[C(1)]).by(BREATHS).db(1.0),
    n(-2.0, 0.45, C(0)).with(&[C(1)]).by(BREATHS).db(2.0),
    n(-1.5, 0.24, C(0)).by(PIPES),
    n(-1.25, 0.24, C(1)).by(PIPES),
    n(-1.0, 0.24, C(2)).by(PIPES),
    n(-0.75, 0.24, C(3)).by(PIPES),
];
/// What the endings of the ordinary attack of the VOICE share.
const VOICE_WIND: &[N] = &[
    n(-4.0, 0.3, C(-1)).by(SCRATCH),
    n(-3.5, 0.3, C(-1)).by(SCRATCH),
    n(-3.0, 0.15, C(0)).by(CORKED),
    n(-2.8, 0.3, C(-2)).by(CROAKS),
];
/// What the endings of the ordinary attack of the SYNTH share.
const SYNTH_WIND: &[N] = &[
    n(-4.0, 0.2, C(0)).by(PLOP),
    n(-3.5, 0.6, C(3)).by(RATTLE),
    n(-2.5, 0.12, T(0)).by(CLICK),
    n(-2.25, 0.12, T(0)).by(CLICK),
    n(-2.0, 1.4, C(-1)).by(ZOOMS),
];
/// What the endings of the ordinary attack of the PIANO share.
const PIANO_WIND: &[N] = &[
    n(-4.0, 0.15, C(2)).by(HAND),
    n(-3.83, 0.15, C(2)).by(HAND),
    n(-3.67, 0.15, C(3)).by(HAND),
    n(-3.5, 0.15, C(3)).by(HAND),
    n(-3.0, 0.2, C(0)).with(&[C(3)]).by(STAC),
    n(-2.5, 0.2, C(0)).with(&[C(3)]).by(STAC),
    n(-2.0, 0.2, C(0)).with(&[C(3)]).by(STAC),
    n(-1.5, 0.2, C(0)).with(&[C(3)]).by(STAC),
    n(-1.0, 0.2, C(0)).with(&[C(3)]).by(STAC),
];
/// A gulp: one key, down an octave; a chord that has gone green.
const GULP: &[Way] = &[Way::Reg(Register::Low), Way::Slide(-1200.0)];
const GREEN: &[Way] = &[Way::Reg(Register::Two), Way::Slide(-300.0), Way::Hairpin(1.0, 0.4)];
/// What the endings of the ordinary attack of the ACCORDION share.
const ACCORDION_WIND: &[N] = &[
    n(-4.0, 0.2, C(0)).by(CHOMP).db(-4.0),
    n(-3.5, 0.2, C(-1)).by(CHOMP).db(-4.0),
    n(-3.0, 0.2, C(0)).by(CHOMP).db(-3.0),
    n(-2.5, 0.2, C(-1)).by(CHOMP).db(-3.0),
    n(-2.0, 0.2, C(0)).by(CHOMP).db(-2.0),
    n(-1.5, 0.2, C(-1)).by(CHOMP).db(-1.0),
    n(-1.1, 0.55, C(1)).with(&[C(2)]).by(PRESSED),
];

pub(super) const ROWS: [Row; 6] = [
    row(
        "PIANO",
        [
            // The ivories: false teeth, wound up; they clack over; bite; and what a bite does to teeth: they chatter, slower and slower;
            // and fall over
            own(PIANO_WIND, &[&[n(0.0, 0.4, C(0)).with(&[L(0), L(3)])]]).act(&[
                n(1.0, 0.15, C(3)).with(&[C(0)]).by(STOP),
                n(1.33, 0.15, C(3)).with(&[C(0)]).by(STOP),
                n(1.67, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-1.0),
                n(2.05, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-2.0),
                n(2.5, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-3.0),
                n(3.25, 0.4, C(-2)).by(STAC),
            ]),
            // SUSTAIN: something hangs over you, on a rope: creak; and is hauled up: krrk; krrk; tonk, dry wood: that was only its bench; and a
            // strand of the rope goes: twang; and one more, lower: twang; and the last one: twang; and THEN the piano
            own(
                &[
                    n(-4.0, 0.9, L(2)).by(ROPE),
                    n(-2.0, 0.4, L(1)).by(ROPE),
                    n(-1.85, 0.3, L(2)).by(ROPE),
                    n(-1.5, 0.3, L(2)).by(ROPE),
                    n(-1.35, 0.4, L(3)).by(ROPE),
                ],
                &[&[n(0.0, 0.2, L(1)).with(&[L(2)]).by(HAND), n(0.21, 0.5, C(0)).by(TWANG)]],
            )
            .act(&[
                n(1.0, 0.5, C(2)).by(TWANG),
                n(2.0, 0.5, C(1)).by(TWANG),
                n(3.0, 0.6, C(0)).by(TWANG),
            ])
            .alone(&[
                n(0.55, 0.4, C(2)).by(TWANG),
                n(2.05, 1.6, L(0)).with(&[L(1), L(3), C(0)]).by(RINGS),
            ])
            .off(&[
                n(0.0, 0.2, C(-1)).with(&[L(0), L(1), L(2)]),
                n(0.2, 1.6, L(0)).with(&[L(1), L(3), C(0)]).by(RINGS),
            ])
            .under(-5.0),
            // GLISSANDO: a small fan: open, shut; and a giant one, right through to the one: prrrt
            own(
                &[
                    n(-3.5, 0.13, S(0)),
                    n(-3.38, 0.13, S(1)),
                    n(-3.25, 0.13, S(2)),
                    n(-3.12, 0.13, S(3)),
                    n(-3.0, 0.2, S(4)),
                    n(-2.5, 0.13, S(4)),
                    n(-2.38, 0.13, S(3)),
                    n(-2.25, 0.13, S(2)),
                    n(-2.12, 0.13, S(1)),
                    n(-2.0, 0.2, S(0)),
                    n(-1.5, 0.13, S(-9)),
                    n(-1.38, 0.13, S(-7)),
                    n(-1.25, 0.13, S(-5)),
                    n(-1.12, 0.13, S(-3)),
                    n(-1.0, 0.13, S(-1)),
                    n(-0.88, 0.13, S(1)),
                    n(-0.75, 0.13, S(3)),
                    n(-0.63, 0.13, S(5)),
                    n(-0.5, 0.13, S(7)),
                    n(-0.38, 0.13, S(9)),
                    n(-0.25, 0.13, S(11)),
                    n(-0.12, 0.12, S(13)),
                ],
                &[&[n(0.0, 1.2, C(5)).with(&[C(3), C(4), C(0)])]],
            ),
            // 88 KEYS: tok, tok, tok: they are stood up; a push; they all go over; and one falls late
            own(
                &[
                    n(-4.0, 0.17, C(5)).by(STAC),
                    n(-3.0, 0.17, C(4)).by(STAC),
                    n(-2.0, 0.17, C(3)).by(STAC),
                    n(-1.5, 0.13, S(12)),
                    n(-1.38, 0.13, S(11)),
                    n(-1.25, 0.13, S(10)),
                    n(-1.12, 0.13, S(8)),
                    n(-1.0, 0.13, S(7)),
                    n(-0.88, 0.13, S(5)),
                    n(-0.75, 0.13, S(4)),
                    n(-0.63, 0.13, S(2)),
                ],
                &[
                    &[n(0.0, 0.9, C(-1)).with(&[L(0), L(1), L(2), C(0)])],
                    &[n(0.0, 0.45, C(4)).with(&[C(3)])],
                    &[n(0.0, 0.45, C(3)).with(&[C(2)])],
                    &[n(0.0, 0.9, C(2)).with(&[C(1)])],
                ],
            )
            .stays(&[n(3.0, 0.2, C(6)).by(STAC)]),
        ],
    )
    .again(&[
        // they have been chewing: gum: a breath; a longer one; and the longest, higher and higher; and you sit in the bubble; and it
        // bursts: a hand flat on the keys; oh, two sour notes
        own(PIANO_WIND, &[&[n(0.0, 0.4, C(0)).with(&[L(0), L(3)])]]).act(&[
            n(0.45, 0.08, S(0)),
            n(0.53, 0.08, S(1)).slur(),
            n(0.61, 0.1, S(2)).slur(),
            n(0.8, 0.08, S(1)),
            n(0.88, 0.08, S(2)).slur(),
            n(0.96, 0.08, S(3)).slur(),
            n(1.04, 0.12, S(4)).slur(),
            n(1.25, 0.08, S(2)),
            n(1.33, 0.08, S(3)).slur(),
            n(1.41, 0.08, S(4)).slur(),
            n(1.49, 0.08, S(5)).slur(),
            n(1.57, 0.08, S(6)).slur(),
            n(1.65, 0.35, S(7)).slur(),
            n(2.25, 0.3, H(0)).with(&[H(1), H(2), H(5), H(6)]).by(HAND).hard(),
            n(2.75, 0.3, H(1)).with(&[H(7)]).db(-3.0),
            n(3.1, 0.6, H(0)).with(&[H(6)]).db(-5.0),
        ]),
        // a toothbrush: up and down, up and down, up and down, quicker than you can look; and TING, how they glint; and ting
        own(PIANO_WIND, &[&[n(0.0, 0.4, C(0)).with(&[L(0), L(3)])]]).act(&[
            n(0.45, 0.1, C(2)).by(STAC).db(-2.0),
            n(0.58, 0.1, C(3)).by(STAC).db(-2.0),
            n(0.71, 0.1, C(2)).by(STAC).db(-2.0),
            n(0.84, 0.1, C(3)).by(STAC).db(-2.0),
            n(0.97, 0.1, C(2)).by(STAC).db(-1.0),
            n(1.1, 0.1, C(3)).by(STAC).db(-1.0),
            n(1.23, 0.1, C(2)).by(STAC).db(-1.0),
            n(1.36, 0.1, C(3)).by(STAC).db(-1.0),
            n(1.49, 0.1, C(2)).by(STAC),
            n(1.62, 0.1, C(3)).by(STAC),
            n(1.75, 0.1, C(2)).by(STAC),
            n(1.88, 0.1, C(3)).by(STAC),
            n(2.75, 0.45, T(0)).by(RINGS),
            n(3.25, 0.7, T(1)).by(RINGS).db(-2.0),
        ]),
    ]),
    row(
        "ORGAN",
        [
            // The pipes, and who lives in them: three breaths; the pipes; and out of the last one, a cork, toot: a small ghost: hm? hm?; and
            // down again
            own(ORGAN_WIND, &[&[n(0.0, 1.0, C(3)).with(&[C(0), C(1), C(2)]).by(GRAND)]]).stays(&[
                n(1.5, 0.14, C(4)).by(CORK),
                n(1.8, 0.4, C(4)).by(HOLLOW),
                n(2.25, 0.5, C(5)).by(ASKS),
                n(3.0, 0.6, C(4)).by(WIND).db(-2.0),
            ]),
            // CATHEDRAL: a bell; a bell; and the third takes the ghost up with it; and stone goes on stone, krr, krrr, krrrr; its walls hold
            // their breath: glup, glup, glup; and there is nothing in it but wind, that falls, and falls; plink, the smallest pipe; and stone
            // for stone it is gone
            own(
                &[
                    n(-4.0, 0.45, C(3)).with(&[C(-1)]).by(BELL),
                    n(-3.5, 0.45, C(3)).with(&[C(-1)]).by(BELL),
                    n(-3.0, 0.45, C(3)).by(TEARS_OFF),
                    n(-2.5, 0.2, L(0)).by(STONE),
                    n(-2.0, 0.3, L(0)).by(STONE),
                    n(-1.5, 0.14, S(0)).by(GULPS),
                    n(-1.35, 0.3, L(0)).by(STONE),
                    n(-1.0, 0.14, S(2)).by(GULPS),
                    n(-0.7, 0.14, S(4)).by(GULPS),
                ],
                &[&[n(0.0, 1.9, C(4)).with(&[H(1)]).by(WIND)]],
            )
            .stays(&[
                n(1.0, 0.5, S(7)).by(WIND).db(-4.0),
                n(2.0, 0.2, C(-1)).by(GULPS).db(-3.0),
                n(2.9, 0.2, T(0)).by(SMALLEST),
                n(3.3, 0.24, L(0)).by(STONE).db(-3.0),
                n(3.55, 0.17, L(0)).by(STONE).db(-4.0),
                n(3.75, 0.12, L(0)).by(STONE).db(-5.0),
            ])
            .band(&[(0.1, 2.8, -6.0)]),
            // PULL ALL STOPS: a stop a beat, one chord; and what comes out of it is bigger each time
            own(
                &[
                    n(-4.0, 0.9, C(0)).with(&[C(1), C(2)]).by(TOOT),
                    n(-3.0, 0.9, C(0)).with(&[C(1), C(2)]).by(STRINGS),
                    n(-2.0, 0.9, C(0)).with(&[C(1), C(2)]).by(PIPES),
                    n(-1.0, 0.48, C(0)).with(&[C(1), C(2)]).by(CHORUS),
                ],
                &[
                    &[n(0.0, 0.7, C(1)).by(TRUMPET)],
                    &[n(0.0, 0.7, C(0)).with(&[C(-1)]).by(TRUMPET)],
                    &[n(0.0, 1.4, C(-1)).with(&[C(-2), L(0), C(1)]).by(FULL)],
                ],
            ),
            // TOCCATA, for five bats: a note each, the famous kind, higher and higher; a gust, and they are one; the CHORD, and it
            // bites; and it drinks: gulp, gulp, gulp, gulp, like a bottle; hic; hic; and five notes that stagger home
            own(
                &[
                    n(-4.0, 0.3, S(4)).by(PIPES),
                    n(-3.5, 0.3, S(5)).by(PIPES),
                    n(-3.0, 0.3, S(7)).by(PIPES),
                    n(-2.5, 0.3, S(8)).by(PIPES),
                    n(-2.0, 0.7, S(9)).by(PIPES),
                    n(-1.0, 0.45, C(2)).by(UP_AND_GONE),
                ],
                &[
                    &[n(0.0, 0.45, C(0)).with(&[L(0), L(2), C(1), C(2)]).by(FULL)],
                    &[n(0.0, 0.45, C(1)).with(&[L(1), C(0), C(2)]).by(FULL)],
                    &[n(0.0, 0.45, C(2)).with(&[L(0), C(0), C(1)]).by(FULL)],
                ],
            )
            .stays(&[
                n(0.5, 0.3, C(1)).by(GULPS),
                n(1.0, 0.3, C(0)).by(GULPS),
                n(1.5, 0.3, C(-1)).by(GULPS),
                n(2.0, 0.3, L(0)).by(GULPS),
                n(2.4, 0.1, C(4)).by(SMALLEST),
                n(2.9, 0.1, C(5)).by(SMALLEST),
                n(3.1, 0.1, S(9)).by(SMALLEST).db(-3.0),
                n(3.27, 0.1, S(7)).by(SMALLEST).db(-3.0),
                n(3.42, 0.1, S(8)).by(SMALLEST).db(-4.0),
                n(3.61, 0.1, S(5)).by(SMALLEST).db(-5.0),
                n(3.77, 0.1, S(6)).by(SMALLEST).db(-6.0),
            ]),
        ],
    )
    .again(&[
        // the second time it is an owl: ... a flurry of feathers, and toot; hoo-hoo; its head goes round, a tick, a tick, a tick,
        // right round; and down again
        own(ORGAN_WIND, &[&[n(0.0, 0.42, C(3)).with(&[C(0), C(1), C(2)]).by(GRAND)]]).stays(&[
            n(0.5, 0.2, C(1)).by(HOLLOW),
            n(0.74, 0.22, C(1)).by(HOLLOW),
            n(1.5, 0.07, S(0)).by(SMALLEST).db(-5.0),
            n(1.61, 0.07, S(1)).by(SMALLEST).db(-5.0),
            n(1.72, 0.07, S(2)).by(SMALLEST).db(-5.0),
            n(1.83, 0.07, S(3)).by(SMALLEST).db(-5.0),
            n(1.94, 0.07, S(4)).by(SMALLEST).db(-5.0),
            n(2.9, 0.5, C(2)).by(WIND).db(-1.0),
        ]),
        // the third time it is a spider: ... up you go; and down on its thread, a jerk, a jerk, a jerk; set down, softly; and up
        own(ORGAN_WIND, &[&[n(0.0, 0.7, C(3)).with(&[C(0), C(1), C(2)]).by(GRAND)]]).stays(&[
            n(0.9, 0.3, C(4)).by(WIND),
            n(1.5, 0.3, C(3)).by(WIND),
            n(2.0, 0.3, C(2)).by(WIND),
            n(2.35, 0.15, C(0)).by(CORK).db(-2.0),
            n(3.0, 0.5, C(2)).by(UP_AND_GONE),
        ]),
    ]),
    row(
        "ACCORDION",
        [
            // Bellows bite: chomp, chomp, over the page; it opens wide; BITE; and it shakes you, as a terrier shakes a slipper; burp;
            // something of you comes up, paper; it unfolds; and flutters off
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(CHOMP).db(-4.0),
                    n(-3.5, 0.2, C(-1)).by(CHOMP).db(-4.0),
                    n(-3.0, 0.2, C(0)).by(CHOMP).db(-3.0),
                    n(-2.5, 0.2, C(-1)).by(CHOMP).db(-3.0),
                    n(-2.0, 0.2, C(0)).by(CHOMP).db(-2.0),
                    n(-1.5, 0.2, C(-1)).by(CHOMP).db(-1.0),
                    n(-1.1, 0.55, C(1)).with(&[C(2)]).by(PRESSED),
                ],
                &[&[
                    n(0.0, 0.2, C(-1)).with(&[C(-2)]).by(CHOMP),
                    n(0.25, 0.2, C(0)).with(&[C(-1)]).by(CHOMP),
                ]],
            )
            .stays(&[
                n(0.5, 0.2, C(-1)).with(&[C(0)]).by(CHOMP).db(-2.0),
                n(0.75, 0.2, C(0)).with(&[C(-1)]).by(CHOMP).db(-3.0),
                n(1.0, 0.2, C(-1)).with(&[C(0)]).by(CHOMP).db(-3.0),
                n(1.5, 0.4, C(-2)).by(BURP),
                n(2.5, 0.1, C(5)).by(RATTLED),
                n(2.62, 0.1, C(6)).by(RATTLED),
                n(2.75, 0.2, C(4)).by(FLUTTERS).db(-3.0),
                n(3.0, 0.15, C(5)).by(FLUTTERS).db(-5.0),
                n(3.2, 0.15, C(5)).by(FLUTTERS).db(-5.0),
                n(3.4, 0.2, C(4)).by(FLUTTERS).db(-6.0),
                n(3.65, 0.2, C(5)).by(FLUTTERS).db(-8.0),
            ]),
            // POLKA: it walks like a spring down the stairs: up, FLOP; up, FLOP; up, FLOP; on your head: one ring, no more; prrrrt, down it runs;
            // it pulls; FLOP; and it stands, quite still; and falls over
            own(
                &[
                    n(-4.0, 0.3, L(0)).with(&[T(0)]).by(BUTTONS).hard(),
                    n(-3.5, 0.25, C(1)).by(RISES_IN),
                    n(-3.0, 0.3, L(1)).with(&[T(1)]).by(BUTTONS).hard(),
                    n(-2.5, 0.25, C(1)).by(RISES_IN),
                    n(-2.0, 0.3, L(0)).with(&[T(0)]).by(BUTTONS).hard(),
                    n(-1.5, 0.25, C(2)).by(RISES_IN),
                    n(-1.0, 0.3, L(1)).with(&[T(1)]).by(BUTTONS).hard(),
                ],
                &[
                    &[n(0.0, 0.3, C(4)).by(JINGLES)],
                    &[n(0.0, 0.3, L(0)).with(&[T(0)]).by(BUTTONS)],
                    &[n(0.0, 0.3, L(1)).with(&[T(1)]).by(BUTTONS)],
                ],
            )
            .act(&[
                n(0.5, 0.09, S(7)).by(RATTLED),
                n(0.6, 0.09, S(6)).by(RATTLED),
                n(0.7, 0.09, S(5)).by(RATTLED),
                n(0.8, 0.09, S(4)).by(RATTLED),
                n(1.5, 0.4, C(1)).by(RISES_IN),
                n(3.0, 0.4, C(0)).with(&[C(1), C(2), C(3)]).by(ALL).db(-4.0),
                n(3.45, 0.5, C(3)).by(UNWINDS).db(-3.0),
            ])
            .alone(&[
                n(2.5, 0.2, L(0)).with(&[T(0)]).by(BUTTONS).db(-3.0),
                n(3.0, 0.2, L(1)).with(&[T(1)]).by(BUTTONS).db(-5.0),
                n(3.5, 0.2, L(0)).with(&[T(0)]).by(BUTTONS).db(-7.0),
            ]),
            // SQUEEZEBOX: a paper bag: pop, pop, pop; clack; clack; it breathes in, and in, and in; and plays you one chord, and it is the wrong
            // one; and wheezes; hee; haw; hee; haw, lower; it holds its breath; and there goes the cork
            own(
                &[
                    n(-4.0, 0.1, C(2)).by(SPITS),
                    n(-3.5, 0.1, C(3)).by(SPITS),
                    n(-3.0, 0.1, C(4)).by(SPITS),
                    n(-2.5, 0.1, C(-1)).by(BUTTONS).hard(),
                    n(-2.0, 0.1, C(0)).by(BUTTONS).hard(),
                    n(-1.7, 1.18, C(1)).by(BREATHES_IN).db(5.0),
                ],
                &[&[n(0.0, 0.95, C(0)).with(&[H(1), H(6), H(11)]).by(WHEEZES)]],
            )
            .act(&[
                n(1.0, 0.4, H(12)).by(HEE_HAW),
                n(1.5, 0.4, H(7)).by(HEE_HAW),
                n(2.0, 0.4, H(11)).by(HEE_HAW),
                n(2.5, 0.4, H(6)).by(HEE_HAW),
                n(3.1, 0.2, C(1)).by(SPITS).db(2.0),
            ])
            .alone(&[
                n(0.6, 0.35, C(0)).by(WHEEZES),
                n(2.05, 1.0, C(1)).by(UNWINDS),
                n(3.1, 0.1, C(2)).by(BUTTONS).db(-2.0),
                n(3.27, 0.1, C(1)).by(BUTTONS).db(-3.0),
                n(3.44, 0.1, C(2)).by(BUTTONS).db(-4.0),
                n(3.6, 0.1, C(0)).by(BUTTONS).db(-5.0),
            ]),
            // FULL BELLOWS: three strokes of a pump; balloons; and let go: all over the room
            own(
                &[
                    n(-3.67, 0.8, C(0)).by(DRAWN),
                    n(-2.7, 0.5, C(0)).by(AIR).db(5.0),
                    n(-1.85, 0.5, C(1)).by(AIR).db(5.0),
                    n(-1.0, 0.48, C(2)).by(AIR).db(5.0),
                ],
                &[
                    &[n(0.0, 0.7, C(2)).with(&[C(0), C(1), C(-1)]).by(ALL)],
                    &[n(0.0, 0.45, C(1)).with(&[C(0)]).by(SHAKEN)],
                    &[n(0.0, 0.45, C(3)).with(&[C(2)]).by(SHAKEN)],
                ],
            )
            .stays(&[n(1.5, 1.5, C(5)).by(BALLOON), n(3.25, 0.4, C(0)).by(AIR).db(-3.0)]),
        ],
    )
    .again(&[
        // GULP: it has swallowed you whole; a lump goes down the bellows: fat; lower; and lower; a cork: PLOP, out you come; three
        // hops home; mm
        own(
            ACCORDION_WIND,
            &[&[n(0.0, 0.12, C(1)).with(&[C(0)]).by(CHOMP), n(0.13, 0.32, C(0)).by(GULP)]],
        )
        .act(&[
            n(0.5, 0.25, C(-1)).with(&[C(-2)]).by(CHOMP),
            n(1.0, 0.25, C(-2)).with(&[L(1)]).by(CHOMP),
            n(1.42, 0.18, L(0)).by(CHOMP).db(1.0),
            n(1.62, 0.16, C(5)).by(SPITS).hard(),
            n(2.0, 0.12, C(4)).by(FLUTTERS).db(-3.0),
            n(2.42, 0.12, C(5)).by(FLUTTERS).db(-3.0),
            n(2.82, 0.12, C(4)).by(FLUTTERS).db(-4.0),
            n(3.1, 0.8, C(1)).with(&[C(2)]).by(DRAWN).db(-2.0),
        ])
        .alone(&[
            n(2.1, 0.12, C(4)).by(FLUTTERS).db(-3.0),
            n(2.5, 0.12, C(5)).by(FLUTTERS).db(-3.0),
            n(2.9, 0.12, C(4)).by(FLUTTERS).db(-4.0),
        ]),
        // crunch; crunch; hm; and it goes green: a sour chord, that sinks; and spits you out, wet; and wipes its mouth; and wipes it;
        // and wipes it
        own(
            ACCORDION_WIND,
            &[&[
                n(0.0, 0.18, C(-1)).with(&[C(-2)]).by(CHOMP),
                n(0.3, 0.15, C(0)).with(&[C(-1)]).by(CHOMP),
            ]],
        )
        .act(&[
            n(0.5, 0.42, H(0)).with(&[H(1), H(6)]).by(GREEN),
            n(1.0, 0.2, C(1)).by(SPITS).db(2.0),
            n(1.5, 0.25, C(2)).by(WIPES),
            n(1.88, 0.2, C(1)).by(WIPES).db(-1.0),
            n(2.15, 0.3, C(2)).by(WIPES).db(-2.0),
        ])
        .alone(&[
            n(0.5, 0.42, H(0)).with(&[H(1), H(6)]).by(GREEN),
            n(2.08, 0.25, C(1)).by(WIPES).db(-1.0),
            n(2.45, 0.3, C(2)).by(WIPES).db(-2.0),
        ]),
    ]),
    row(
        "SYNTH",
        [
            // Drag and drop: the pointer pops out; it is shaken; click-click; and pulled at you: click; it lets go, and off you roll
            // into your friends; you are not straight: click, a little; click, a little; there
            own(
                SYNTH_WIND,
                &[&[
                    n(0.0, 0.12, T(0)).with(&[C(0)]).by(CLICK),
                    n(0.12, 0.4, C(0)).by(SQUASHED),
                ]],
            )
            .act(&[
                n(2.25, 0.12, T(0)).by(CLICK),
                n(2.4, 0.2, C(-1)).by(PLOP),
                n(3.0, 0.12, T(0)).by(CLICK).db(-2.0),
                n(3.5, 0.12, T(0)).by(CLICK).db(-2.0),
            ]),
            // RESIZE: click: eight handles pop up; squeezed small; click, and it creaks; pulled wide: down; pulled tall:
            // up; it wobbles, wah, wah, wah; and is tiny; plop
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(PLOP),
                    n(-2.5, 0.12, T(0)).by(CLICK),
                    n(-2.35, 0.1, C(0)).by(STOP),
                    n(-2.22, 0.1, C(1)).by(STOP),
                    n(-2.09, 0.1, C(2)).by(STOP),
                    n(-1.96, 0.3, C(3)).by(STOP),
                    n(-1.5, 0.4, C(2)).by(FALLS),
                    n(-1.0, 0.12, T(0)).by(CLICK),
                    n(-0.87, 0.35, C(0)).by(RISES),
                ],
                &[&[n(0.0, 0.8, C(3)).by(WIDE)], &[n(0.0, 0.45, C(0)).by(TALL)]],
            )
            .stays(&[
                n(1.5, 0.45, C(0)).by(JELLY),
                n(2.0, 0.45, C(0)).by(JELLY).db(-3.0),
                n(2.5, 0.45, C(0)).by(JELLY).db(-6.0),
                n(3.0, 0.2, T(0)).by(STOP),
                n(3.5, 0.2, C(0)).by(PLOP),
            ]),
            // SCREENSAVER: click, and a frame is pulled open, wider; an old screen whistles; ping, off the wall; ping;
            // will it hit the corner? it will; bang, bang, bang; click, and the screen goes out
            own(
                &[
                    n(-4.0, 0.12, T(0)).by(CLICK).db(-3.0),
                    n(-3.0, 0.12, T(0)).by(CLICK),
                    n(-2.75, 0.6, C(0)).by(RISES),
                    n(-2.0, 0.8, C(1)).by(RISES),
                    n(-1.0, 0.45, C(2)).by(RISES),
                ],
                &[
                    &[n(0.0, 0.3, C(3)).with(&[C(0)]).by(STOP), n(0.5, 0.2, C(4)).by(STOP)],
                    &[
                        n(0.0, 0.2, C(2)).with(&[C(-1)]).by(STOP),
                        n(0.25, 0.7, T(0)).by(WHISTLES),
                    ],
                    &[
                        n(0.0, 0.12, C(0)).with(&[C(3)]),
                        n(0.13, 0.12, C(1)).with(&[C(4)]),
                        n(0.26, 0.12, C(2)).with(&[C(5)]),
                        n(0.39, 0.5, C(3)).with(&[C(0), C(1), C(2)]),
                    ],
                ],
            )
            .stays(&[
                n(2.95, 0.12, C(4)).by(PLOP).pan(-0.6),
                n(3.15, 0.12, C(5)).by(PLOP).pan(0.6),
                n(3.4, 0.12, T(0)).by(CLICK),
                n(3.55, 0.4, T(0)).by(GOES_OUT).db(-4.0),
            ])
            .band(&[(1.05, 1.95, -24.0)]),
            // LOST CURSOR: where is it? shaken: it grows; shaken: lower, and louder; and again; CLICK, as big as a
            // house; and everything it touched runs off in a hundred copies; zip, wiped away
            own(
                &[
                    n(-4.0, 0.6, C(5)).by(RATTLE).db(-6.0),
                    n(-3.0, 0.6, C(3)).by(RATTLE).db(-3.0),
                    n(-2.0, 0.6, C(0)).by(RATTLE),
                    n(-1.0, 0.45, L(0)).by(RATTLE).db(3.0),
                ],
                &[&[n(0.0, 0.7, C(0)).by(HUGE)]],
            )
            .stays(&[
                n(2.0, 0.12, C(3)).by(STOP),
                n(2.25, 0.12, C(4)).by(STOP),
                n(2.44, 0.12, C(3)).by(STOP),
                n(2.6, 0.12, C(5)).by(STOP),
                n(2.73, 0.1, C(4)).by(STOP),
                n(2.86, 0.55, C(0)).by(ZOOMS),
                n(3.5, 0.2, C(-1)).by(PLOP),
            ]),
        ],
    )
    .again(&[
        // ... the machine hangs: click, and it is bigger; click, bigger; click; a beach ball rolls in: boing; boing; and it does not
        // stop: boing, boing, boing, softer; until the pointer pricks it: BANG
        own(
            &[
                n(-3.7, 0.1, T(0)).by(CLICK),
                n(-3.58, 0.5, C(0)).by(RISES),
                n(-3.0, 0.1, T(0)).by(CLICK),
                n(-2.88, 0.34, C(1)).by(RISES),
                n(-2.5, 0.1, T(0)).by(CLICK),
                n(-2.38, 0.34, C(2)).by(RISES),
                n(-2.0, 1.4, C(-1)).by(ZOOMS),
            ],
            &[&[n(0.0, 0.45, C(-1)).by(BOING).hard()]],
        )
        .act(&[
            n(1.5, 0.42, C(0)).by(BOING).db(-4.0),
            n(2.0, 0.42, C(1)).by(BOING).db(-5.0),
            n(2.5, 0.42, C(0)).by(BOING).db(-6.0),
            n(3.0, 0.25, T(0)).by(HUGE).db(2.0),
        ])
        .alone(&[
            n(2.05, 0.42, C(1)).by(BOING).db(-5.0),
            n(2.5, 0.42, C(0)).by(BOING).db(-6.0),
            n(3.0, 0.25, T(0)).by(HUGE).db(2.0),
        ]),
        // ... the mouse itself: it is swung by its tail, faster and faster; click-clack, on your head; thud; plop, plop, two ears, two
        // eyes; it sniffs, and sniffs; and zips home
        own(
            &[
                n(-4.0, 0.9, C(0)).by(JELLY).db(-3.0),
                n(-3.0, 0.45, C(1)).by(JELLY).db(-1.0),
                n(-2.5, 0.45, C(2)).by(JELLY),
                n(-2.0, 1.4, C(-1)).by(ZOOMS),
            ],
            &[&[n(0.0, 0.1, T(1)).with(&[C(1)]).by(CLICK), n(0.14, 0.1, T(0)).by(CLICK)]],
        )
        .act(&[
            n(1.45, 0.18, C(-1)).by(PLOP).db(2.0),
            n(1.75, 0.15, C(2)).by(PLOP),
            n(1.95, 0.15, C(3)).by(PLOP),
            n(2.15, 0.07, T(2)).by(CLICK).db(-5.0),
            n(2.3, 0.07, T(2)).by(CLICK).db(-5.0),
            n(2.45, 0.07, T(2)).by(CLICK).db(-5.0),
            n(2.6, 0.7, C(3)).by(WIDE).db(-2.0),
        ])
        .alone(&[
            n(2.05, 0.15, C(2)).by(PLOP),
            n(2.25, 0.15, C(3)).by(PLOP),
            n(2.45, 0.07, T(2)).by(CLICK).db(-5.0),
            n(2.6, 0.7, C(3)).by(WIDE).db(-2.0),
        ]),
    ]),
    row(
        "TURNTABLES",
        [
            // The green one: rip, not this; rip, not this; there it is; and it flies; bonk, on your head, and on to the next head; and a
            // terrier runs after it: scratch-scratch-scratch, SNAP; and lifts its leg; a thin, thin line
            own(
                &[
                    n(-4.0, 0.22, C(1)).by(TEAR),
                    n(-3.5, 0.22, C(2)).by(TEAR),
                    n(-3.0, 0.22, C(0)).by(CHIRP),
                    n(-2.0, 1.45, C(0)).by(SCRIBBLE).db(-3.0),
                ],
                &[&[n(0.0, 0.24, C(-1)).by(CHIRP)], &[n(0.0, 0.24, C(1)).by(CHIRP)]],
            )
            .stays(&[
                n(0.43, 0.08, C(0)).by(CHIRP).db(-5.0),
                n(0.53, 0.08, C(1)).by(CHIRP).db(-5.0),
                n(0.63, 0.08, C(0)).by(CHIRP).db(-5.0),
                n(0.73, 0.08, C(1)).by(CHIRP).db(-5.0),
                n(0.85, 0.16, C(2)).by(CHIRP).hard(),
                n(1.5, 1.0, C(4)).by(SCRIBBLE).db(-4.0),
                n(3.0, 0.2, C(0)).by(CHIRP).db(-4.0),
            ]),
            // SCRATCH: wicka; and wacka
            own(
                &[
                    n(-4.0, 0.9, C(0)).by(BABY),
                    n(-3.0, 0.9, C(0)).by(BABY),
                    n(-2.0, 0.45, C(0)).by(BABY),
                    n(-1.5, 0.45, C(0)).by(BABY),
                    n(-1.0, 0.45, C(0)).by(CHOPS),
                ],
                &[
                    &[n(0.0, 0.45, C(0)).by(BABY), n(0.5, 0.24, C(0)).by(CHIRP)],
                    &[n(0.0, 0.8, C(0)).by(TEAR)],
                ],
            ),
            // REWIND: a pencil winds the tape; everything runs backwards; zip, a bun of tape on your head; the pencil turns, and tock, it
            // sits; and it comes undone: rip
            own(
                &[
                    n(-4.0, 0.45, C(0)).by(CHIRP),
                    n(-3.5, 0.45, C(0)).by(CHIRP),
                    n(-3.0, 0.45, C(0)).by(CHIRP),
                    n(-2.0, 1.45, C(0)).by(BACK),
                ],
                &[
                    &[n(0.0, 0.14, C(0)).by(BACK), n(0.15, 0.6, C(2)).by(FORWARD)],
                    &[n(0.0, 0.9, C(0)).by(FORWARD)],
                ],
            )
            .stays(&[
                n(0.8, 0.45, C(3)).by(SCRIBBLE).db(-3.0),
                n(1.3, 0.16, C(-1)).by(CHIRP).hard(),
                n(3.1, 0.35, C(2)).by(TEAR).db(-2.0),
            ]),
            // BASS DROP: once a beat, twice, four times; nothing; a fish: plop; and the record comes down
            own(
                &[
                    n(-4.0, 0.3, C(0)),
                    n(-3.0, 0.24, C(1)),
                    n(-2.5, 0.24, C(1)),
                    n(-2.0, 0.17, C(2)),
                    n(-1.75, 0.17, C(2)),
                    n(-1.5, 0.17, C(3)),
                    n(-1.25, 0.17, C(3)),
                ],
                &[&[n(0.0, 0.7, C(-1)).with(&[C(0), C(1)])]],
            )
            .stays(&[n(2.0, 0.9, C(0)).by(CHOPS)])
            .band(&[(-1.0, -0.5, -40.0)]),
        ],
    )
    .again(&[
        // a beat, far away, in its own ears; off with the headphones, and away; clap, on yours; and now you have it: a wub on every
        // eighth; and off again; and far away
        own(
            &[
                n(-3.5, 0.2, C(-1)).db(-6.0),
                n(-3.0, 0.2, C(0)).db(-6.0),
                n(-2.5, 0.2, C(-1)).db(-6.0),
                n(-2.0, 1.4, C(0)).by(FORWARD),
            ],
            &[
                &[n(0.0, 0.24, C(0)).with(&[C(2)]).by(CHIRP)],
                &[n(0.0, 0.24, C(1)).with(&[C(3)]).by(CHIRP)],
            ],
        )
        .act(&[
            n(0.5, 0.28, C(-1)).by(CHOPS),
            n(1.0, 0.28, C(0)).by(CHOPS),
            n(1.5, 0.28, C(-1)).by(CHOPS),
            n(2.0, 0.24, C(2)).by(CHIRP),
            n(2.5, 0.2, C(0)).db(-8.0),
            n(3.0, 0.2, C(-1)).db(-9.0),
            n(3.5, 0.2, C(0)).db(-10.0),
        ]),
        // a yo-yo: down, and up; once right round; and off; clack; round and round you its string goes, and zip, it is off again; and
        // winds itself up, lower and lower
        own(
            &[
                n(-4.0, 0.9, C(0)).by(BABY),
                n(-3.0, 0.9, C(1)).by(BABY),
                n(-2.0, 1.45, C(0)).by(BACK).db(-2.0),
            ],
            &[&[n(0.0, 0.16, C(2)).by(CHIRP)], &[n(0.0, 0.16, C(3)).by(CHIRP)]],
        )
        .stays(&[
            n(1.15, 0.4, C(3)).by(FORWARD),
            n(1.75, 0.4, C(2)).by(BACK).db(-1.0),
            n(2.25, 0.4, C(1)).by(BACK).db(-2.0),
            n(2.75, 0.6, C(-1)).by(BACK).db(-3.0),
        ]),
    ]),
    row(
        "VOICE",
        [
            // The frog in its throat: it clears it: krr, krr; a cork: plop; and a croak: there sits a frog, and looks at you, and does not make
            // a sound; WET, its tongue; and it reels it in; gulp; its throat swells; and swells; gulp
            own(
                VOICE_WIND,
                &[
                    &[n(0.0, 0.2, C(1)).with(&[C(0)]).by(WET)],
                    &[n(0.0, 0.2, C(2)).with(&[C(1)]).by(WET)],
                ],
            )
            .stays(&[
                n(1.5, 0.48, C(1)).by(REELED),
                n(2.0, 0.25, C(-1)).by(GULPED),
                n(2.5, 0.5, C(-2)).by(BUBBLE).db(2.0),
                n(3.0, 0.3, C(-2)).by(GULPED),
            ])
            .band(&[(-2.3, -0.5, OUT)]),
            // DOO-WOP: three of them sway, and hum: dm, dm, dm; and butt you, politely: tonk, says the coconut; tonk, a third higher; and all
            // three: a chord; and they comb their quiffs: swish, swish; swish, swish; and so slowly
            own(
                &[
                    n(-4.0, 0.25, C(-2)).by(SWAYS),
                    n(-3.67, 0.25, C(-1)).by(SWAYS),
                    n(-3.33, 0.25, S(5)).by(SWAYS).db(-2.0),
                    n(-3.0, 0.25, C(-1)).by(SWAYS),
                    n(-2.67, 0.25, C(-2)).by(SWAYS),
                    n(-2.33, 0.25, S(5)).by(SWAYS).db(-2.0),
                    n(-2.0, 0.25, C(-2)).by(SWAYS),
                    n(-1.67, 0.25, C(-1)).by(SWAYS),
                    n(-1.33, 0.25, S(5)).by(SWAYS).db(-2.0),
                    n(-1.0, 0.3, C(0)).by(SWAYS),
                ],
                &[
                    &[n(0.0, 0.3, C(0)).by(TONK)],
                    &[n(0.0, 0.3, C(1)).by(TONK)],
                    &[n(0.0, 0.9, C(2)).with(&[C(0), C(1)]).by(HUM_CHORD)],
                ],
            )
            .stays(&[
                n(2.5, 0.15, C(1)).by(COMB),
                n(2.7, 0.15, C(1)).by(COMB),
                n(3.0, 0.15, C(2)).by(COMB),
                n(3.2, 0.15, C(2)).by(COMB),
                n(3.5, 0.2, C(0)).by(COMB).db(-3.0),
                n(3.75, 0.2, C(0)).by(COMB).db(-5.0),
            ])
            .alone(&[
                n(2.5, 0.15, C(1)).by(COMB),
                n(2.7, 0.15, C(1)).by(COMB),
                n(3.0, 0.15, C(2)).by(COMB),
                n(3.2, 0.15, C(2)).by(COMB),
                n(3.5, 0.2, C(0)).by(COMB).db(-3.0),
                n(3.75, 0.2, C(0)).by(COMB).db(-5.0),
            ]),
            // YODEL: down in the valley, up on the peak, and back it comes from the other side; higher; higher; one step too many: and
            // three balls of snow, whump, whump, whump; tick, tick, tick: eyes and a nose; not a sound; and then it comes, all of it
            own(
                &[
                    n(-4.0, 0.24, C(-1)).by(VALLEY),
                    n(-3.76, 0.24, S(4)).by(PEAK).slur(),
                    n(-3.5, 0.24, C(-1)).by(ECHO).db(-6.0),
                    n(-3.26, 0.24, S(4)).by(ECHO).db(-7.0).slur(),
                    n(-3.0, 0.24, C(0)).by(VALLEY),
                    n(-2.76, 0.24, S(5)).by(PEAK).slur(),
                    n(-2.5, 0.24, C(0)).by(ECHO).db(-6.0),
                    n(-2.26, 0.24, S(5)).by(ECHO).db(-7.0).slur(),
                    n(-2.0, 0.24, C(1)).by(VALLEY),
                    n(-1.76, 0.24, S(7)).by(PEAK).slur(),
                    n(-1.5, 0.24, C(1)).by(ECHO).db(-6.0),
                    n(-1.26, 0.24, S(7)).by(ECHO).db(-7.0).slur(),
                ],
                &[&[n(0.0, 0.22, C(-2)).by(CORKED)], &[n(0.0, 0.22, C(-1)).by(CORKED)]],
            )
            .act(&[
                n(1.0, 0.22, C(-1)).by(CORKED).db(-1.0),
                n(2.0, 0.22, C(0)).by(CORKED).db(-1.0),
                n(2.25, 0.07, C(3)).by(TONK).db(-4.0),
                n(2.4, 0.07, C(3)).by(TONK).db(-4.0),
                n(2.55, 0.07, C(4)).by(TONK).db(-4.0),
                n(3.0, 0.97, L(0)).by(SLOPE).db(2.0),
            ])
            .off(&[
                n(0.0, 1.3, L(0)).with(&[L(1), L(2)]).by(SNOW),
                n(1.6, 0.35, T(1)).by(DINGS),
            ])
            .band(&[(-1.0, -0.5, -14.0)]),
            // MIC DROP: held up; let go; thump; clonk; and it squeals a little
            own(
                &[n(-4.0, 2.9, C(0)).by(HUMS), n(-1.0, 0.48, C(3)).by(WHEE)],
                &[&[n(0.0, 0.2, L(0)).with(&[L(2)]).by(THUD)]],
            )
            .stays(&[
                n(1.0, 0.2, C(-1)).by(THUD),
                n(1.5, 0.2, C(-1)).by(THUD).db(-4.0),
                n(2.0, 0.8, C(5)).by(SQUEAL).db(-3.0),
            ]),
        ],
    )
    .again(&[
        // it misses you: wet, on the glass beside you; the rubber creaks; and creaks; and smack, all of the frog comes flying after its
        // tongue; something hums round and round it; hop; hop, home
        own(
            &[
                n(-4.0, 0.3, C(-1)).by(SCRATCH),
                n(-3.5, 0.3, C(-1)).by(SCRATCH),
                n(-3.0, 0.15, C(0)).by(CORKED),
                n(-2.8, 0.3, C(-2)).by(CROAKS),
                n(-1.0, 0.15, C(2)).by(WET),
                n(-0.85, 0.15, C(3)).by(RUBBER),
                n(-0.68, 0.17, C(4)).by(RUBBER),
            ],
            &[
                &[n(0.0, 0.25, L(0)).with(&[L(2)]).by(WET), n(0.02, 0.3, L(0)).by(THUD)],
                &[n(0.0, 0.25, L(1)).with(&[L(3)]).by(WET), n(0.02, 0.3, L(1)).by(THUD)],
            ],
        )
        .stays(&[
            n(1.5, 0.95, C(3)).by(FLY),
            n(2.5, 0.15, C(0)).by(CORKED).db(-2.0),
            n(3.0, 0.15, C(1)).by(CORKED).db(-3.0),
        ])
        .band(&[(-2.3, -1.0, OUT)]),
        // it has its mouth full, of you: smack; a band snaps home, and the cork goes IN; and OUT you come, POP; clonk, on your
        // neighbour; and splat; it shakes the drops off; a fly comes by, and stops; slurp; gulp
        own(
            VOICE_WIND,
            &[
                &[
                    n(0.0, 0.14, C(1)).with(&[C(0)]).by(WET),
                    n(0.16, 0.3, C(1)).by(REELED),
                    n(0.5, 0.14, C(0)).by(CORKED),
                ],
                &[n(0.0, 0.12, C(3)).by(TONK)],
            ],
        )
        .act(&[
            n(0.8, 0.12, C(2)).by(CORKED).db(3.0),
            n(1.5, 0.14, C(-1)).by(WET),
            n(1.66, 0.24, T(0)).by(FLY).db(-7.0),
            n(2.4, 0.1, C(1)).by(SCRATCH).db(-4.0),
            n(2.5, 0.22, C(0)).by(RUBBER).db(-1.0),
            n(2.8, 0.25, C(-1)).by(GULPED),
        ])
        .alone(&[
            n(0.5, 0.1, C(0)).by(TONK).db(-3.0),
            n(2.05, 0.25, C(-1)).by(CRUNCHES),
            n(2.5, 0.25, C(-1)).by(CRUNCHES),
            n(2.95, 0.3, C(1)).by(SPAT).db(2.0),
            n(3.3, 0.1, C(4)).by(TONK).db(-3.0),
            n(3.45, 0.1, C(3)).by(TONK).db(-5.0),
            n(3.6, 0.1, C(4)).by(TONK).db(-7.0),
        ])
        .band(&[(-2.3, -0.5, OUT)]),
    ]),
];
