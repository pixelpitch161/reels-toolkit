//! The keys, the turntables and the voice.

use bf_sound::voice::engine2::play::{Mute, Register, Technique};

use super::P::{C, L, S, T};
use super::ways::{FALLS, RISES, SAGS, STAC, STOP};
use super::{Row, n, own, row};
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
const QUACK: &[Way] = &[Way::Reg(Register::Musette), Way::Slide(-300.0), Way::Hairpin(1.0, 0.3)];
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
/// A voice: "la", "oh", "doo", "wop", as hard as it goes, humming, in the head, sliding down in it, the vocal fry.
const LA: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Vowel(0.5)];
const OH: &[Way] = &[Way::Vowel(0.3)];
const DOO: &[Way] = &[Way::Vowel(0.0)];
const WOP: &[Way] = &[Way::Vowel(0.4), Way::Stop];
const YEAH: &[Way] = &[Way::Tech(Technique::Belt), Way::Vowel(0.6), Way::Scoop(-200.0)];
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

pub(super) const ROWS: [Row; 6] = [
    row(
        "PIANO",
        [
            // Piano roll: false teeth, wound up; they clack over; bite; chatter, slower and slower; and fall over
            own(
                &[
                    n(-4.0, 0.15, C(2)).by(HAND),
                    n(-3.83, 0.15, C(2)).by(HAND),
                    n(-3.67, 0.15, C(3)).by(HAND),
                    n(-3.5, 0.15, C(3)).by(HAND),
                    n(-2.5, 0.2, C(0)).with(&[C(3)]).by(STAC),
                    n(-2.0, 0.2, C(0)).with(&[C(3)]).by(STAC),
                    n(-1.5, 0.2, C(0)).with(&[C(3)]).by(STAC),
                    n(-1.0, 0.2, C(0)).with(&[C(3)]).by(STAC),
                ],
                &[&[n(0.0, 0.4, C(0)).with(&[L(0), L(3)])]],
            )
            .act(&[
                n(1.0, 0.15, C(3)).with(&[C(0)]).by(STOP),
                n(1.33, 0.15, C(3)).with(&[C(0)]).by(STOP),
                n(1.67, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-1.0),
                n(2.05, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-2.0),
                n(2.5, 0.15, C(3)).with(&[C(0)]).by(STOP).db(-3.0),
                n(3.25, 0.4, C(-2)).by(STAC),
            ]),
            // SUSTAIN: it hangs over you, and swings, darker each time; it stands, and rings on; and down it comes
            own(
                &[
                    n(-4.0, 1.4, C(1)).with(&[C(2), C(3)]).by(RINGS).db(-3.0),
                    n(-2.5, 1.4, C(0)).with(&[C(1), C(2)]).by(RINGS).db(-1.0),
                    n(-1.0, 0.48, C(-1)).with(&[C(0), C(1)]).by(RINGS),
                ],
                &[&[n(0.0, 3.8, C(1)).with(&[C(-1), C(0), C(2)]).by(RINGS)]],
            )
            .off(&[
                n(0.0, 0.2, C(-1)).with(&[L(0), L(1), L(2)]),
                n(0.2, 1.4, L(0)).with(&[L(1), L(3), C(0)]).by(RINGS),
            ]),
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
    ),
    row(
        "ORGAN",
        [
            // The pipes: three breaths; the pipes; and out of the last one: a cork, and a toy train
            own(
                &[
                    n(-4.0, 0.7, C(0)).with(&[C(1)]).by(BREATHS),
                    n(-3.0, 0.7, C(0)).with(&[C(1)]).by(BREATHS).db(1.0),
                    n(-2.0, 0.45, C(0)).with(&[C(1)]).by(BREATHS).db(2.0),
                    n(-1.5, 0.24, C(0)).by(PIPES),
                    n(-1.25, 0.24, C(1)).by(PIPES),
                    n(-1.0, 0.24, C(2)).by(PIPES),
                    n(-0.75, 0.24, C(3)).by(PIPES),
                ],
                &[&[n(0.0, 1.0, C(3)).with(&[C(0), C(1), C(2)]).by(GRAND)]],
            )
            .stays(&[
                n(1.5, 0.14, C(4)).by(CORK),
                n(1.75, 0.22, C(4)).with(&[C(3)]).by(TOOT),
                n(2.0, 0.8, C(4)).with(&[C(3)]).by(TOOT),
            ]),
            // CATHEDRAL: three breaths, deeper; it stands there like a room; and one small bell rings
            own(
                &[
                    n(-4.0, 0.9, C(2)).with(&[C(1)]).by(BREATHS),
                    n(-3.0, 0.9, C(1)).with(&[C(0)]).by(BREATHS),
                    n(-2.0, 0.45, C(0)).with(&[C(-1)]).by(BREATHS),
                    n(-1.5, 0.95, C(-1)).with(&[C(-2)]).by(STRINGS),
                ],
                &[&[n(0.0, 1.0, C(4)).with(&[C(-3), C(-1), C(2)]).by(CHORUS)]],
            )
            .stays(&[
                n(1.0, 0.7, C(5)).by(BELL),
                n(2.0, 0.7, C(5)).by(BELL),
                n(3.0, 0.7, C(5)).by(BELL),
            ]),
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
            // TOCCATA: twelve pipes, one after the other, down; a shake; the chord, and twice more
            own(
                &[
                    n(-4.0, 0.24, S(9)).by(PIPES),
                    n(-3.75, 0.24, S(8)).by(PIPES),
                    n(-3.5, 0.24, S(9)).by(PIPES),
                    n(-3.25, 0.24, S(7)).by(PIPES),
                    n(-3.0, 0.24, S(6)).by(PIPES),
                    n(-2.75, 0.24, S(5)).by(PIPES),
                    n(-2.5, 0.24, S(4)).by(PIPES),
                    n(-2.25, 0.24, S(3)).by(PIPES),
                    n(-2.0, 0.24, S(2)).by(PIPES),
                    n(-1.75, 0.24, S(1)).by(PIPES),
                    n(-1.5, 0.24, S(0)).by(PIPES),
                    n(-1.25, 0.24, S(-1)).by(PIPES),
                    n(-1.0, 0.12, S(0)).by(PIPES),
                    n(-0.88, 0.12, S(1)).by(PIPES),
                    n(-0.75, 0.12, S(0)).by(PIPES),
                    n(-0.63, 0.12, S(1)).by(PIPES),
                ],
                &[
                    &[n(0.0, 0.8, C(0)).with(&[L(0), L(2), C(1), C(2)]).by(FULL)],
                    &[n(0.0, 0.45, C(1)).with(&[L(1), C(0), C(2)]).by(FULL)],
                    &[n(0.0, 0.9, C(2)).with(&[L(0), C(0), C(1)]).by(FULL)],
                ],
            )
            .stays(&[
                n(1.5, 0.4, C(1)).with(&[L(1), C(0), C(2)]).by(CHORUS),
                n(2.0, 0.9, C(0)).with(&[L(0), C(1), C(2)]).by(CHORUS),
            ]),
        ],
    ),
    row(
        "ACCORDION",
        [
            // Bellows bite: a caterpillar: out, in; chomp, chomp; it shakes you; burps; and a butterfly flies off
            own(
                &[
                    n(-4.0, 0.9, C(0)).with(&[C(1)]).by(DRAWN),
                    n(-3.0, 0.9, C(1)).with(&[C(2)]).by(PRESSED),
                    n(-2.0, 0.7, C(0)).with(&[C(1)]).by(DRAWN),
                    n(-1.25, 0.7, C(2)).with(&[C(3)]).by(PRESSED),
                ],
                &[&[
                    n(0.0, 0.2, C(-1)).with(&[C(-2)]).by(CHOMP),
                    n(0.25, 0.4, C(0)).with(&[C(-1)]).by(CHOMP),
                ]],
            )
            .stays(&[
                n(1.0, 0.8, C(-1)).with(&[C(0)]).by(SHAKEN),
                n(2.25, 0.4, C(-2)).by(BURP),
                n(3.0, 0.8, C(4)).by(FLUTTERS).db(-2.0),
            ]),
            // POLKA: a duck: oom, pah, pah; it pecks, flaps, bumps into them; and bows
            own(
                &[
                    n(-4.0, 0.3, C(-2)).by(BUTTONS),
                    n(-3.5, 0.2, C(1)).with(&[C(0)]).by(STAC),
                    n(-3.0, 0.3, C(-1)).by(BUTTONS),
                    n(-2.5, 0.2, C(1)).with(&[C(0)]).by(STAC),
                    n(-2.0, 0.3, C(-2)).by(BUTTONS),
                    n(-1.5, 0.2, C(1)).with(&[C(0)]).by(STAC),
                    n(-1.0, 0.45, C(1)).by(QUACK),
                ],
                &[
                    &[n(0.0, 0.3, C(3)).by(QUACK), n(0.33, 0.4, C(2)).by(QUACK)],
                    &[n(0.0, 0.8, C(2)).by(FLUTTERS)],
                    &[n(0.0, 0.5, C(-1)).with(&[C(-2), C(0)]).by(CHOMP)],
                ],
            )
            .stays(&[n(3.0, 0.3, C(1)).by(QUACK), n(3.5, 0.4, C(0)).by(QUACK).db(-3.0)]),
            // SQUEEZEBOX: a ruff pressed tighter a beat; a bite, dry; and it breathes in it: in, out
            own(
                &[
                    n(-4.0, 0.9, C(0)).with(&[C(1), C(2)]).by(PRESSED),
                    n(-3.0, 0.7, C(1)).with(&[C(2), C(3)]).by(PRESSED),
                    n(-2.0, 0.5, C(2)).with(&[C(3), C(4)]).by(PRESSED),
                    n(-1.0, 0.3, C(3)).with(&[C(4)]).by(PRESSED),
                ],
                &[&[n(0.0, 0.2, C(1)).with(&[C(0), C(2)]).by(STOP)]],
            )
            .act(&[
                n(1.0, 0.8, C(0)).by(DRAWN).db(-2.0),
                n(2.0, 0.8, C(-1)).by(PRESSED).db(-2.0),
                n(3.0, 0.6, C(0)).by(DRAWN).db(-4.0),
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
    ),
    row(
        "SYNTH",
        [
            // Drag and drop: the pointer pops out; it is shaken; click-click; and pulled at you: click; it lets go, and
            // off you roll into your friends
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(PLOP),
                    n(-3.5, 0.6, C(3)).by(RATTLE),
                    n(-2.5, 0.12, T(0)).by(CLICK),
                    n(-2.25, 0.12, T(0)).by(CLICK),
                    n(-2.0, 1.4, C(-1)).by(ZOOMS),
                ],
                &[&[
                    n(0.0, 0.12, T(0)).with(&[C(0)]).by(CLICK),
                    n(0.12, 0.4, C(0)).by(SQUASHED),
                ]],
            )
            .act(&[n(2.25, 0.12, T(0)).by(CLICK), n(2.6, 0.2, C(-1)).by(PLOP)]),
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
    ),
    row(
        "TURNTABLES",
        [
            // The ring is the record: this one? no; this? no; this one! It saws through; and comes home the same way
            own(
                &[
                    n(-4.0, 0.24, C(0)).by(CHIRP),
                    n(-3.0, 0.24, C(0)).by(CHIRP),
                    n(-2.0, 0.24, C(0)).by(CHIRP),
                    n(-1.0, 0.45, C(0)).by(FORWARD),
                ],
                &[&[n(0.0, 0.5, C(0)).by(SCRIBBLE), n(0.55, 0.3, C(0))]],
            )
            .stays(&[n(2.0, 0.8, C(0)).by(BACK), n(3.0, 0.2, C(0)).by(CHIRP)]),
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
            // REWIND: a pencil winds the tape; everything runs backwards; and once more, forwards
            own(
                &[
                    n(-4.0, 0.45, C(0)).by(CHIRP),
                    n(-3.5, 0.45, C(0)).by(CHIRP),
                    n(-3.0, 0.45, C(0)).by(CHIRP),
                    n(-2.0, 1.45, C(0)).by(BACK),
                ],
                &[&[n(0.0, 0.9, C(0)).by(BACK)], &[n(0.0, 0.9, C(0)).by(FORWARD)]],
            )
            .stays(&[n(2.0, 0.9, C(0)).by(FORWARD)]),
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
    ),
    row(
        "VOICE",
        [
            // Karaoke line: la la la, la, oh; and the big word; and the machine's echo of it
            own(
                &[
                    n(-4.0, 0.45, S(0)).by(LA),
                    n(-3.5, 0.45, S(1)).by(LA),
                    n(-3.0, 0.9, S(2)).by(LA),
                    n(-2.0, 0.9, S(4)).by(LA),
                    n(-1.0, 0.48, S(2)).by(OH),
                ],
                &[&[n(0.0, 1.4, C(3)).by(YEAH)]],
            )
            .stays(&[
                n(2.0, 0.7, C(3)).by(OH).pan(-0.7).db(-2.0),
                n(3.0, 0.7, C(3)).by(OH).pan(0.7).db(-6.0),
            ]),
            // DOO-WOP: three of them: doo; wop; sh-boom
            own(
                &[
                    n(-3.0, 0.4, C(0)).by(DOO),
                    n(-2.0, 0.4, C(1)).by(DOO),
                    n(-1.0, 0.4, C(2)).by(DOO),
                ],
                &[
                    &[n(0.0, 0.8, C(2)).with(&[C(1), C(0)]).by(DOO)],
                    &[n(0.0, 0.3, C(3)).with(&[C(2), C(1)]).by(WOP)],
                    &[
                        n(0.0, 0.2, C(2)).with(&[C(1), C(0)]).by(WOP),
                        n(0.25, 1.4, C(1)).with(&[C(0), C(-1)]).by(OH),
                    ],
                ],
            ),
            // WORD STEPS: it walks up the scale, a word a step; till the last one bursts; and slides down on its seat
            own(
                &[
                    n(-4.0, 0.7, S(-2)).by(LA),
                    n(-2.5, 0.45, S(-1)).by(LA),
                    n(-2.0, 0.45, S(0)).by(LA),
                    n(-1.5, 0.45, S(1)).by(LA),
                    n(-1.0, 0.45, S(2)).by(LA),
                ],
                &[
                    &[n(0.0, 0.45, S(0)).by(LA)],
                    &[n(0.0, 0.45, S(2)).by(LA)],
                    &[n(0.0, 0.45, S(4)).by(LA)],
                ],
            )
            .stays(&[
                n(0.5, 0.45, S(1)).by(LA),
                n(1.0, 0.45, S(2)).by(LA),
                n(1.5, 0.45, S(3)).by(LA),
                n(2.0, 0.45, S(4)).by(LA),
                n(2.5, 0.45, S(5)).by(LA),
                n(3.0, 0.45, S(6)).by(LA),
                n(3.5, 0.45, S(7)).by(WHEE),
            ])
            .off(&[
                n(0.0, 0.45, C(0)).by(YEAH),
                n(0.5, 0.24, C(-1)).by(LA),
                n(0.75, 0.7, C(-2)).by(SAGS),
            ]),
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
    ),
];
