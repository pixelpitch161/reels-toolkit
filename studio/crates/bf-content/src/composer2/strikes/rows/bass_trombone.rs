//! BASS TROMBONE's attacks as they are heard, as `bf-shows/src/fighters/bass_trombone.rs` draws them. One low note, dead
//! at once, is stone set down on the page; and it comes whenever nobody looks.

use bf_sound::voice::engine2::play::{Mute, Technique};

use super::P::{C, L, T};
use super::ways::*;
use super::{Row, n, own, row};
use crate::composer2::idiom::Way;

/// A forehead of marble on glass, under a hood: round, and nothing rings.
const BONK: &[Way] = &[Way::Mute(Mute::Cup), Way::Stop];
/// He whistles to himself.
const WHISTLES: &[Way] = &[
    Way::Mute(Mute::Cup),
    Way::Tongue(Technique::SoftTongue),
    Way::Hairpin(0.6, 0.2),
];
/// A step of stone, and not all of it has come along.
const DRAGS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-150.0), Way::Hairpin(1.0, 0.2)];
/// Somebody who has seen us; and something that has noticed.
const ASKS: &[Way] = &[Way::Mute(Mute::Cup), Way::Slide(200.0), Way::Staccato];
/// A stare: held, it trembles, and trembles more; and that of two eyes with nobody behind them.
const STARES: &[Way] = &[Way::Tongue(Technique::SoftTongue), Way::Vibrato(10.0)];
const TREMBLES: &[Way] = &[Way::Wobble(35.0, 6.0)];
const TEARS: &[Way] = &[Way::Wobble(90.0, 9.0), Way::Hairpin(0.7, 1.0)];
/// A pigeon: a purr deep in its breast.
const COOS: &[Way] = &[
    Way::Tongue(Technique::SoftTongue),
    Way::Tech(Technique::Growl),
    Way::Hairpin(0.9, 0.3),
];
/// Five pairs of wings.
const WINGS: &[Way] = &[
    Way::Tongue(Technique::Breath),
    Way::Tech(Technique::Flutter),
    Way::Slide(700.0),
    Way::Hairpin(0.9, 0.3),
];
/// He stands on one corner, and that is a small one.
const TEETERS: &[Way] = &[Way::Wobble(120.0, 4.0), Way::Hairpin(0.5, 0.8)];
/// He has come down like a tree, and goes on down.
const TIMBER: &[Way] = &[Way::Slide(-1000.0), Way::Hairpin(1.0, 0.2)];
/// The bell of a churchyard; and stone on stone.
const TOLLS: &[Way] = &[Way::Vibrato(18.0), Way::Hairpin(1.0, 0.1)];
const CLONK: &[Way] = &[Way::Mute(Mute::Straight), Way::Stop];
/// A funeral march for one who is still there; and what that one has to say about it.
const MARCHES: &[Way] = &[Way::Mute(Mute::Cup), Way::Hairpin(1.0, 0.4)];
const PROTESTS: &[Way] = &[Way::Mute(Mute::Straight), Way::Slide(400.0), Way::Staccato];
/// Something fat sits down.
const WHUMPS: &[Way] = &[Way::Tongue(Technique::Breath), Way::Mute(Mute::Cup), Way::Fall(-500.0)];
const PLOPS: &[Way] = &[Way::Mute(Mute::Cup), Way::Fall(-900.0), Way::Staccato];
/// He rises, a heave at a time; he bows, all the slide there is; and once more, for he is sorry.
const HEAVES: &[Way] = &[Way::Tech(Technique::Growl), Way::Scoop(-400.0), Way::Hairpin(0.3, 1.0)];
const STOOPS: &[Way] = &[Way::Slide(-300.0), Way::Hairpin(0.3, 0.9)];
const BOWS: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.6)];
const BOWS_AGAIN: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(-1200.0), Way::Hairpin(1.0, 0.5)];
/// Oh; oh dear; and a nose that sniffs.
const SADDER: &[Way] = &[Way::Plunger(1.0, 0.0), Way::Slide(-200.0)];
const SNIFFS: &[Way] = &[Way::Tongue(Technique::Breath), Way::Slide(300.0), Way::Staccato];

pub(super) const ROWS: [Row; 1] = [row(
    "BASS TROMBONE",
    [
        // Don't look now, behind you: he is set down; you blink, and he is gone; something heavy, and nobody is there. BONK;
        // and he is where he was. Tick, that is your lids: a step, dragged, he is nearer; tick: and that one is high, for he
        // stands on his head; a pigeon coos; and your eyes water. With you gone he is upside down at once; and the pigeon
        own(
            &[
                n(-4.0, 0.15, L(0)).by(STOP).db(-3.0),
                n(-3.0, 0.15, L(0)).by(STOP).db(-1.5),
                n(-1.0, 0.15, L(0)).by(STOP).hard(),
            ],
            &[&[n(0.0, 0.25, C(-1)).by(BONK)]],
        )
        .act(&[
            n(0.75, 0.15, L(0)).by(STOP),
            n(1.25, 0.1, T(1)).by(TIN).db(-2.0),
            n(1.5, 0.35, L(1)).by(DRAGS),
            n(2.0, 0.1, T(1)).by(TIN).db(-2.0),
            n(2.25, 0.3, T(2)).by(WHISTLES),
            n(3.0, 0.15, C(2)).by(COOS),
            n(3.18, 0.2, C(1)).by(COOS),
            n(3.5, 0.4, C(1)).by(TEARS).db(-2.0),
        ])
        .alone(&[
            n(1.0, 0.25, T(2)).by(WHISTLES),
            n(1.4, 0.15, C(2)).by(COOS),
            n(1.58, 0.2, C(1)).by(COOS),
        ]),
        // CONDOLENCES: the bell, three times; a wreath of stone, and it bounces; the march, dum, dum, da-dum, and you hop
        // in between; and the slab, as low as it goes, and it breaks
        own(
            &[
                n(-3.0, 0.9, C(0)).with(&[L(0)]).by(TOLLS).db(-2.0),
                n(-2.0, 0.9, C(0)).with(&[L(0)]).by(TOLLS).db(-1.0),
                n(-1.0, 0.48, C(0)).with(&[L(0)]).by(TOLLS),
            ],
            &[&[n(0.0, 0.2, L(3)).with(&[L(0)]).by(CLONK)]],
        )
        .act(&[
            n(0.62, 0.15, L(2)).by(CLONK).db(-3.0),
            n(1.0, 0.38, C(0)).by(MARCHES),
            n(1.4, 0.15, T(0)).by(PROTESTS).db(-1.0),
            n(2.0, 0.38, C(0)).by(MARCHES),
            n(2.4, 0.15, T(0)).by(PROTESTS),
            n(2.75, 0.2, C(0)).by(MARCHES),
            n(3.0, 0.6, C(0)).by(MARCHES),
        ])
        .alone(&[
            n(0.75, 0.22, C(0)).by(MARCHES),
            n(1.0, 0.22, C(0)).by(MARCHES),
            n(1.25, 0.22, C(0)).by(MARCHES),
            n(1.5, 0.7, C(0)).by(MARCHES),
        ])
        .off(&[n(0.0, 0.8, L(0)).by(GROWL), n(0.85, 0.7, L(2)).by(FALLS).db(-2.0)]),
        // PIGEONS: a coo, they have seen you; they get up; and off they are, all of them. Whump, on you; whump, whump. It
        // turns round, and coos, and is fatter; plop, an egg; crack, crack; a peep; and that one sits down on you too, and
        // coos as its mother does, only higher. With you gone it sits on in the air; it notices
        own(
            &[
                n(-3.0, 0.2, C(2)).by(COOS),
                n(-2.75, 0.24, C(1)).by(COOS),
                n(-2.5, 0.4, C(2)).by(COOS).db(-2.0),
                n(-2.0, 1.4, C(0)).by(WINGS).db(-1.0),
            ],
            &[
                &[n(0.0, 0.35, C(0)).with(&[L(0)]).by(WHUMPS)],
                &[n(0.0, 0.35, C(-1)).by(WHUMPS)],
                &[n(0.0, 0.35, C(-2)).by(WHUMPS)],
            ],
        )
        .act(&[
            n(1.2, 0.2, C(1)).by(COOS),
            n(1.42, 0.35, C(0)).by(COOS),
            n(2.0, 0.2, T(1)).by(PLOPS),
            n(2.5, 0.1, T(2)).by(TIN),
            n(2.72, 0.1, T(1)).by(TIN),
            n(2.95, 0.2, T(0)).by(ASKS),
            n(3.5, 0.15, T(1)).by(COOS),
            n(3.68, 0.2, T(2)).by(COOS),
        ])
        .alone(&[
            n(1.08, 0.25, C(2)).by(ASKS),
            n(1.5, 0.2, C(1)).by(FALLS),
            n(1.72, 0.25, C(-1)).by(WHUMPS),
            n(2.0, 0.2, T(1)).by(PLOPS).db(-2.0),
            n(2.5, 0.1, T(2)).by(TIN).db(-2.0),
            n(2.95, 0.2, T(0)).by(ASKS).db(-2.0),
            n(3.5, 0.15, T(1)).by(COOS).db(-2.0),
        ]),
        // SO SORRY: he rises; and rises; sees you: oh; and bows. All the slide he has, on to you. Wah: what has he done? Wah,
        // sadder. And he bows once more, longer; and comes up: where is his nose? You have it. With you gone it sniffs
        own(
            &[
                n(-4.0, 0.8, L(1)).by(HEAVES).db(-2.0),
                n(-3.0, 0.8, L(2)).by(HEAVES),
                n(-2.0, 0.35, C(2)).by(ASKS),
                n(-1.0, 0.48, C(1)).by(STOOPS),
            ],
            &[
                &[n(0.0, 0.95, L(3)).with(&[L(0)]).by(BOWS)],
                &[n(0.0, 1.0, L(3)).by(BOWS_AGAIN)],
            ],
        )
        .act(&[
            n(1.45, 0.45, C(2)).by(WAH),
            n(2.0, 0.4, C(1)).by(SADDER),
            n(3.15, 0.18, C(2)).by(ASKS),
            n(3.35, 0.1, T(0)).by(KA),
        ])
        .alone(&[
            n(1.45, 0.45, C(2)).by(WAH),
            n(2.0, 0.4, C(1)).by(SADDER),
            n(3.0, 0.15, T(1)).by(SNIFFS),
            n(3.25, 0.15, T(1)).by(SNIFFS),
        ]),
    ],
)
.again(&[
    // ... do not blink: he is set down, and it stares; and stares; and it waters, and breaks off. BONK; and he stands where he
    // stood. Once more; a lid of stone grinds down, clack: it is he; and you hop, and hop. With you gone two eyes stare on,
    // and blink; and so does he
    own(
        &[
            n(-4.0, 0.15, L(0)).by(STOP).db(-2.0),
            n(-3.0, 0.98, C(1)).by(STARES).db(-3.0),
            n(-2.0, 0.98, C(1)).by(TREMBLES).db(-2.0).slur(),
            n(-1.0, 0.4, C(1)).by(TEARS).slur(),
        ],
        &[&[n(0.0, 0.25, C(-1)).by(BONK)]],
    )
    .act(&[
        n(0.7, 0.15, L(0)).by(STOP),
        n(2.0, 0.48, C(1)).by(TREMBLES).db(-2.0),
        n(2.5, 0.45, L(0)).by(DRAGS),
        n(3.0, 0.2, L(1)).by(CLONK),
        n(3.4, 0.12, T(1)).by(STAC).db(-1.0),
        n(3.62, 0.12, T(0)).by(STAC).db(-1.0),
    ])
    .alone(&[
        n(0.6, 0.95, C(1)).by(TREMBLES).db(-2.0),
        n(1.6, 0.1, T(1)).by(TIN),
        n(1.8, 0.1, T(0)).by(TIN),
        n(3.0, 0.2, L(1)).by(CLONK).db(-2.0),
    ]),
    // ... caught: a step, a step, a st-; there he is, on one corner; a pigeon; he sways. Down he comes, still in his pose; and
    // up him it walks, coo by coo; hop, on to your head; and there it stays. With you gone it sits down on him
    own(
        &[
            n(-4.0, 0.15, L(0)).by(STOP).db(-2.0),
            n(-3.6, 0.15, L(1)).by(STOP).db(-1.0),
            n(-3.3, 0.15, L(0)).by(STOP),
            n(-3.02, 0.08, L(1)).by(KA),
            n(-2.0, 0.2, C(2)).by(COOS),
            n(-1.75, 0.35, C(1)).by(COOS),
            n(-1.0, 0.45, C(-1)).by(TEETERS),
        ],
        &[&[
            n(0.0, 0.12, C(-1)).with(&[L(0)]).by(STOP),
            n(0.13, 0.7, L(3)).by(TIMBER),
        ]],
    )
    .act(&[
        n(1.0, 0.25, C(0)).by(COOS).db(-2.0),
        n(1.5, 0.25, C(1)).by(COOS).db(-1.5),
        n(2.0, 0.25, C(0)).by(COOS).db(-1.0),
        n(2.5, 0.25, C(1)).by(COOS),
        n(3.0, 0.15, T(1)).by(PLOPS),
        n(3.45, 0.4, C(2)).by(COOS),
    ])
    .alone(&[n(1.0, 0.25, C(1)).by(COOS), n(1.5, 0.5, C(0)).by(COOS)]),
])];
