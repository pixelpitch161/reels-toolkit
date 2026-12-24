//! The saxophones.

use bf_sound::voice::engine2::play::Technique;

use super::P::{C, H, L, S, T};
use super::ways::*;
use super::{Row, n, own, row};
use crate::composer2::idiom::Way;

/// A star, a ping: struck, and long in the dark.
const PING: &[Way] = &[Way::Hairpin(1.0, 0.05)];
/// A swarm: the tongue rolled, out of nothing.
const SWARMS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.3, 1.0)];
/// What grows: up a fifth, out of nothing.
const GROWS: &[Way] = &[Way::Slide(700.0), Way::Hairpin(0.2, 1.0)];
/// A rope swung round overhead.
const LASSO: &[Way] = &[Way::Wobble(130.0, 3.2)];
/// Rubber under too much weight, a creak.
const CREAKS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(150.0)];
const RUBBER: &[Way] = &[Way::Slide(600.0), Way::Hairpin(1.0, 0.4)];
/// A steel ruler let go over the edge of a table.
const RULER: &[Way] = &[Way::Wobble(160.0, 12.0), Way::Slide(-600.0), Way::Hairpin(1.0, 0.1)];
/// Two notes shaken: electric.
const TRILL: &[Way] = &[Way::Wobble(120.0, 11.0)];
const SCOOP: &[Way] = &[Way::Scoop(-300.0), Way::Vibrato(30.0)];
/// A growl cut dead.
const CUT: &[Way] = &[Way::Tech(Technique::Growl), Way::Stop];
/// Down an octave, running home.
const HOME: &[Way] = &[Way::Slide(-1200.0), Way::Hairpin(1.0, 0.6)];
/// A goose: the honk, the same out of a small one, a purr, a cork out of its neck, a gulp, a gasp.
const HONK: &[Way] = &[Way::Tech(Technique::Growl), Way::Scoop(-500.0)];
const PEEP: &[Way] = &[Way::Scoop(-400.0), Way::Staccato];
const PURRS: &[Way] = &[Way::Tech(Technique::Flutter), Way::Hairpin(0.3, 0.5)];
const CORK: &[Way] = &[Way::Tech(Technique::Slap), Way::Slide(700.0)];
const GULP: &[Way] = &[Way::Slide(-700.0), Way::Hairpin(1.0, 0.4)];
const GASP: &[Way] = &[Way::Tongue(Technique::Breath), Way::Slide(1200.0)];
/// It pulls, with all it has.
const PULLS: &[Way] = &[Way::Tech(Technique::Growl), Way::Slide(500.0)];
/// Half of it air: they stand and stare; and something that comes up from below.
const SUBTONE: &[Way] = &[Way::Tech(Technique::Subtone)];
const SUB_COMES: &[Way] = &[Way::Tech(Technique::Subtone), Way::Hairpin(0.1, 1.0)];

pub(super) const ROWS: [Row; 7] = [
    row(
        "SOPRANO SAX",
        [
            // Hornet swarm: a sting is whetted, ting; it flies; stings; and the bump swells up
            own(
                &[
                    n(-3.5, 0.22, C(0)).by(FLUTTER),
                    n(-3.25, 0.22, C(1)).by(FLUTTER),
                    n(-3.0, 0.22, C(0)).by(FLUTTER),
                    n(-2.75, 0.22, C(1)).by(FLUTTER),
                    n(-2.5, 0.22, C(0)).by(FLUTTER),
                    n(-2.0, 0.7, C(4)).by(PING).db(-2.0),
                    n(-1.0, 0.45, C(2)).by(SWARMS),
                ],
                &[&[n(0.0, 0.14, C(4)).by(STOP), n(0.16, 0.7, C(3)).by(FLUTTER)]],
            )
            .act(&[n(1.25, 1.5, C(0)).by(GROWS), n(3.0, 0.4, C(3)).by(BOING)]),
            // KICK THE HIVE: it hums; a kick; it breaks; and they are all over, from every side
            own(
                &[
                    n(-4.0, 0.9, C(-1)).by(FLUTTER).db(-6.0),
                    n(-3.0, 0.3, C(0)).by(SLAP).hard(),
                    n(-2.5, 0.25, H(0)).by(FLUTTER),
                    n(-2.25, 0.25, H(1)).by(FLUTTER),
                    n(-2.0, 0.25, H(2)).by(FLUTTER),
                    n(-1.75, 0.25, H(3)).by(FLUTTER),
                    n(-1.5, 0.25, H(4)).by(FLUTTER),
                    n(-1.25, 0.25, H(5)).by(FLUTTER),
                    n(-1.0, 0.25, H(6)).by(FLUTTER),
                    n(-0.75, 0.25, H(7)).by(FLUTTER),
                ],
                &[
                    &[n(0.0, 0.4, C(2)).by(SPLAT).pan(-0.7)],
                    &[n(0.0, 0.4, C(1)).by(SPLAT).pan(0.7)],
                    &[n(0.0, 0.4, C(3)).by(SPLAT).pan(-0.3)],
                    &[n(0.0, 0.7, C(0)).by(SPLAT).pan(0.3)],
                ],
            ),
            // BUZZ OFF: a frame is sawn, twice; it is nailed on; then a tap an eighth: they build; and it hatches
            own(
                &[
                    n(-3.0, 0.7, C(0)).by(FLUTTER),
                    n(-2.0, 0.7, C(1)).by(FLUTTER),
                    n(-1.0, 0.45, C(2)).by(FALLS),
                ],
                &[&[n(0.0, 0.3, C(-1)).by(SLAP), n(0.33, 0.4, C(0)).by(SWARMS)]],
            )
            .act(&[
                n(1.0, 0.12, C(0)).by(CLICK),
                n(1.5, 0.12, C(1)).by(CLICK),
                n(2.0, 0.12, C(0)).by(CLICK),
                n(2.5, 0.12, C(2)).by(CLICK),
                n(3.0, 0.12, C(0)).by(CLICK),
                n(3.5, 0.12, C(1)).by(CLICK),
            ])
            .off(&[
                n(0.0, 0.22, C(1)).by(FLUTTER),
                n(0.25, 0.22, C(2)).by(FLUTTER),
                n(0.5, 0.8, C(3)).by(FLUTTER),
            ]),
            // QUEEN: the guards, the salute; she comes down, and sits
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.75, 0.2, C(0)).by(STAC),
                    n(-3.5, 0.9, C(3)),
                    n(-2.5, 0.45, C(2)),
                    n(-2.0, 0.45, C(1)),
                    n(-1.5, 0.95, C(2)).by(SWARMS),
                ],
                &[&[n(0.0, 2.4, C(3)).by(SHAKE)]],
            ),
        ],
    ),
    row(
        "TENOR SAX",
        [
            // Finders keepers: a cork; four quick feet; it stops and looks; a pull, a squeak; HONK; the squeak is
            // thrown away; it bows, and runs home
            own(
                &[
                    n(-4.0, 0.3, C(0)).by(CORK),
                    n(-3.0, 0.15, C(-1)).by(SLAP).db(-6.0),
                    n(-2.75, 0.15, C(-1)).by(SLAP).db(-4.5),
                    n(-2.5, 0.15, C(-1)).by(SLAP).db(-3.0),
                    n(-2.25, 0.15, C(-1)).by(SLAP).db(-1.5),
                    n(-2.0, 0.2, C(2)).by(SLAP).hard(),
                    n(-1.5, 0.45, C(0)).by(PULLS),
                    n(-1.0, 0.4, C(3)).by(PING),
                ],
                &[&[n(0.0, 0.5, L(0)).with(&[C(2), C(3)]).by(HONK)]],
            )
            .stays(&[
                n(0.6, 0.35, C(4)).by(PING).pan(-0.6),
                n(1.0, 0.35, C(3)).by(PING).pan(0.6).db(-2.0),
                n(1.5, 0.15, L(0)).by(GROWL),
                n(1.66, 0.5, L(3)).by(HONK).slur(),
                n(2.5, 0.15, C(-1)).by(SLAP).db(-3.0),
                n(2.75, 0.15, C(-1)).by(SLAP).db(-5.0),
                n(3.0, 0.15, C(-1)).by(SLAP).db(-7.0),
                n(3.25, 0.15, C(-1)).by(SLAP).db(-9.0),
            ]),
            // MY KIDS!: peep, peep, peep: three small ones look out; they are off, purring; a breath is drawn; feet;
            // the mother's HONK, and the two that peep after her; and they are led home
            own(
                &[
                    n(-4.0, 0.2, T(2)).by(PEEP),
                    n(-3.5, 0.2, T(1)).by(PEEP),
                    n(-3.0, 0.2, T(0)).by(PEEP),
                    n(-2.0, 0.8, C(1)).by(PURRS).db(-4.0),
                    n(-1.1, 0.2, C(0)).by(GASP),
                    n(-0.87, 0.12, C(-1)).by(SLAP),
                    n(-0.75, 0.12, C(-1)).by(SLAP),
                    n(-0.63, 0.12, C(-1)).by(SLAP),
                ],
                &[
                    &[
                        n(0.0, 0.16, L(0)).by(GROWL),
                        n(0.17, 0.6, L(3)).with(&[L(4), L(5)]).by(HONK),
                    ],
                    &[n(0.0, 0.4, T(1)).by(PEEP)],
                    &[n(0.0, 0.4, T(0)).by(PEEP)],
                ],
            )
            .stays(&[
                n(3.0, 0.3, L(3)).by(HONK),
                n(3.4, 0.12, C(-1)).by(SLAP).db(-3.0),
                n(3.55, 0.12, C(-1)).by(SLAP).db(-5.0),
                n(3.7, 0.12, C(-1)).by(SLAP).db(-7.0),
                n(3.85, 0.12, C(-1)).by(SLAP).db(-9.0),
            ]),
            // DO NOT FEED: a crumb falls; tock; one looks up, and then all of them: hush; and they are on it, all at
            // once, across each other; one last peck; fed, they purr
            own(
                &[
                    n(-3.0, 0.8, T(0)).by(FALLS),
                    n(-2.0, 0.15, C(-1)).by(SLAP).hard(),
                    n(-1.5, 0.45, L(0)).by(SUBTONE).db(-5.0),
                    n(-1.0, 0.45, L(0))
                        .with(&[C(-1), S(0), S(1), S(2)])
                        .by(SUBTONE)
                        .db(-4.0),
                ],
                &[
                    &[
                        n(0.0, 0.2, C(3)).with(&[L(0), C(1)]).by(HONK),
                        n(0.25, 0.2, C(2)).by(HONK),
                        n(0.5, 0.2, L(1)).with(&[C(3)]).by(HONK),
                        n(1.0, 0.2, C(0)).with(&[C(2)]).by(HONK),
                        n(1.25, 0.3, C(3)).by(HONK),
                    ],
                    &[n(0.0, 0.15, C(3)).by(SLAP)],
                ],
            )
            .stays(&[n(2.25, 0.3, C(0)).by(SUBTONE), n(2.75, 0.9, T(1)).by(PURRS).db(-3.0)])
            .band(&[(-1.8, -0.5, -14.0)]),
            // MINE NOW: two far honks; something comes up from below; honk, honk; it is caught; gulp, gone; and gone,
            // and gone; it looks round, and out it comes again
            own(
                &[
                    n(-4.0, 0.2, C(3)).by(HONK).db(-5.0),
                    n(-3.5, 0.2, C(3)).by(HONK).db(-5.0),
                    n(-3.0, 1.4, L(0)).by(SUB_COMES),
                    n(-1.5, 0.2, C(3)).by(HONK).db(-3.0),
                    n(-1.25, 0.2, C(3)).by(HONK).db(-3.0),
                    n(-1.0, 0.4, C(0)).by(PULLS),
                ],
                &[&[n(0.0, 0.15, C(0)).with(&[L(0)]).by(SLAP), n(0.16, 0.3, L(0)).by(GROWL)]],
            )
            .stays(&[
                n(0.6, 0.3, C(1)).by(RISES),
                n(1.0, 0.3, C(0)).by(GULP),
                n(1.35, 0.6, C(2)).by(HOME),
                n(2.0, 0.2, L(0)).by(SLAP),
                n(2.25, 0.2, L(1)).by(SLAP),
                n(2.5, 0.24, C(2)).by(TRILL),
                n(2.75, 0.3, C(1)).by(CORK),
                n(3.25, 0.15, C(4)).by(CLICK),
                n(3.5, 0.45, C(3)),
            ]),
        ],
    ),
    row(
        "ALTO SAX",
        [
            // Spotlight solo: clack, click; a lick under the lamp; it finds you; the bulb goes pop somewhere else
            own(
                &[
                    n(-4.0, 0.15, C(0)).by(SLAP),
                    n(-3.5, 0.12, C(2)).by(CLICK).db(3.0),
                    n(-2.75, 0.24, S(2)),
                    n(-2.5, 0.24, S(3)).slur(),
                    n(-2.25, 0.24, S(4)).slur(),
                    n(-2.0, 0.45, S(2)),
                    n(-1.5, 0.95, C(2)).by(COMES),
                ],
                &[&[n(0.0, 1.3, C(3)).by(SCOOP)]],
            )
            .stays(&[n(2.0, 0.12, C(4)).by(STOP), n(2.25, 0.5, C(1)).by(SAGS).db(-4.0)]),
            // CONSTELLATION: a star, a star; a line runs from one to the next; and they land one by one
            own(
                &[
                    n(-3.0, 0.9, C(3)).by(PING),
                    n(-2.0, 0.7, C(4)).by(PING),
                    n(-1.25, 0.18, C(0)),
                    n(-1.06, 0.18, C(1)).slur(),
                    n(-0.87, 0.18, C(2)).slur(),
                    n(-0.68, 0.18, C(3)).slur(),
                ],
                &[
                    &[n(0.0, 0.45, C(2)).by(PING)],
                    &[n(0.0, 0.45, C(4)).by(PING)],
                    &[n(0.0, 0.45, C(1)).by(PING)],
                    &[n(0.0, 1.5, C(3)).with(&[C(2), C(1)])],
                ],
            ),
            // SATELLITE: clack, clack, it unfolds; ping: it has you; ping, ping, ping; the column; and it falls on its head
            own(
                &[
                    n(-3.0, 0.15, C(0)).by(SLAP),
                    n(-2.0, 0.15, C(0)).by(SLAP),
                    n(-1.0, 0.48, C(3)).by(PING),
                ],
                &[&[n(0.0, 0.8, C(3)).with(&[C(0)]).by(PING)]],
            )
            .act(&[
                n(1.0, 0.9, C(3)).by(PING).db(-3.0),
                n(2.0, 0.9, C(3)).by(PING).db(-2.0),
                n(3.0, 0.9, C(3)).by(PING).db(-1.0),
            ])
            .off(&[n(0.0, 1.2, C(-1)).by(HAULS), n(1.5, 0.2, C(0)).by(SLAP)]),
            // LAST DANCE: the riff goes up and down its octave; everybody dances; and one after the other is thrown
            own(
                &[
                    n(-4.0, 0.2, C(0)).by(STAC),
                    n(-3.75, 0.2, C(3)).by(STAC),
                    n(-3.5, 0.2, C(0)).by(STAC),
                    n(-3.25, 0.2, C(3)).by(STAC),
                    n(-3.0, 0.2, C(1)).by(STAC),
                    n(-2.75, 0.2, C(4)).by(STAC),
                    n(-2.5, 0.2, C(1)).by(STAC),
                    n(-2.25, 0.2, C(4)).by(STAC),
                    n(-2.0, 0.2, C(0)).by(STAC),
                    n(-1.75, 0.2, C(3)).by(STAC),
                    n(-1.5, 0.95, C(2)).by(SHAKE),
                ],
                &[
                    &[n(0.0, 0.2, C(1)).with(&[C(0)]).by(STAC), n(0.25, 0.2, C(4)).by(STAC)],
                    &[n(0.0, 0.2, C(0)).with(&[C(-1)]).by(STAC), n(0.25, 0.2, C(3)).by(STAC)],
                    &[n(0.0, 0.2, C(2)).with(&[C(1)]).by(STAC), n(0.25, 0.2, C(4)).by(STAC)],
                    &[n(0.0, 0.2, C(0)).with(&[C(-1)]).by(STAC), n(0.25, 0.7, C(3)).by(SHAKE)],
                ],
            ),
        ],
    ),
    row(
        "BARI SAX",
        [
            // Wrecking ball: the crane creaks; it swings away, and back; and stars: tweet, tweet, tweet
            own(
                &[
                    n(-3.5, 0.9, C(0)).by(CREAKS),
                    n(-2.0, 0.8, C(2)).by(GOES),
                    n(-1.0, 0.48, C(1)).by(ROARS),
                ],
                &[&[n(0.0, 1.1, C(-1)).by(GROWL)]],
            )
            .act(&[
                n(1.5, 0.3, C(4)).by(TRILL).pan(-0.5),
                n(2.0, 0.3, C(5)).by(TRILL).pan(0.5).db(-1.0),
                n(2.5, 0.3, C(4)).by(TRILL).pan(-0.5).db(-3.0),
                n(3.0, 0.3, C(5)).by(TRILL).pan(0.5).db(-5.0),
            ]),
            // GROWL: a peg, a chain; it barks, and barks; it breaks loose, snaps, and does not let go
            own(
                &[
                    n(-3.5, 0.15, C(2)).by(SLAP),
                    n(-2.5, 0.25, C(0)).by(HAULS),
                    n(-2.0, 0.35, C(0)).by(HAULS),
                    n(-1.0, 0.45, C(1)).by(HAULS),
                ],
                &[&[
                    n(0.0, 0.14, C(3)).by(SLAP),
                    n(0.16, 0.3, C(1)).by(GROWL),
                    n(0.5, 0.3, C(0)).by(GROWL),
                ]],
            )
            .stays(&[
                n(1.0, 0.35, C(1)).by(GROWL).db(-2.0),
                n(1.5, 0.35, C(0)).by(GROWL).db(-2.0),
                n(3.0, 0.2, C(1)).by(HAULS),
                n(3.33, 0.3, C(1)).by(HAULS),
            ]),
            // SKANK: click, and behind the beat: clack; and once more; and it swings on, smaller
            own(
                &[
                    n(-3.5, 0.12, C(0)).by(CLICK).db(4.0),
                    n(-3.0, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-2.5, 0.12, C(2)).by(CLICK).db(4.0),
                    n(-1.0, 0.45, C(1)).by(RISES),
                ],
                &[
                    &[
                        n(0.0, 0.12, C(3)).by(CLICK),
                        n(0.5, 0.25, C(0)).with(&[C(1), C(2)]).by(STAC),
                    ],
                    &[
                        n(0.0, 0.12, C(2)).by(CLICK),
                        n(0.5, 0.25, C(-1)).with(&[C(0), C(1)]).by(STAC),
                    ],
                ],
            )
            .stays(&[
                n(2.5, 0.15, C(3)).by(SLAP).db(-2.0),
                n(3.5, 0.15, C(2)).by(SLAP).db(-6.0),
            ]),
            // CABLE SNAP: ping, ping, ping: a strand each; it falls; its cable after it, coil by coil; tink; clack
            own(
                &[
                    n(-4.0, 0.9, C(0)).by(CREAKS),
                    n(-3.0, 0.4, C(2)).by(SLAP),
                    n(-2.0, 0.4, C(3)).by(SLAP),
                    n(-1.0, 0.48, C(4)).by(FALLS),
                ],
                &[&[n(0.0, 0.7, L(0)).with(&[L(2)]).by(GROWL)]],
            )
            .stays(&[
                n(0.75, 0.2, C(1)).by(SLAP),
                n(1.0, 0.2, C(0)).by(SLAP),
                n(1.25, 0.2, C(-1)).by(SLAP),
                n(1.5, 0.2, C(-2)).by(SLAP),
                n(2.25, 0.12, C(5)).by(STOP),
                n(3.0, 0.3, C(0)).by(SLAP),
            ]),
        ],
    ),
    row(
        "BASS SAX",
        [
            // Pad bumpers: a spring drawn back; let go; off a bumper; and ding, ding: it scores
            own(
                &[
                    n(-4.0, 1.8, C(0)).by(GROWS),
                    n(-2.0, 0.3, C(2)).by(SLAP),
                    n(-1.0, 0.3, C(3)).by(SLAP),
                ],
                &[&[n(0.0, 0.15, C(-1)).by(SLAP), n(0.17, 0.6, C(4)).by(PING)]],
            )
            .act(&[n(1.0, 0.24, C(4)).by(PING), n(1.25, 0.6, C(4)).by(PING)]),
            // FLIPPERS: flip, flap; it is held up, and batted
            own(
                &[
                    n(-3.0, 0.15, C(0)).by(SLAP),
                    n(-2.5, 0.15, C(2)).by(SLAP),
                    n(-1.0, 0.45, C(1)).by(RISES),
                ],
                &[&[n(0.0, 0.4, C(1)).by(HAULS), n(0.5, 0.2, C(3)).by(SLAP)]],
            ),
            // MULTIBALL: five balls click into a row; the gate drops; and one after the other goes off, a step up each
            own(
                &[
                    n(-4.0, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-3.75, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-3.5, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-3.25, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-3.0, 0.12, C(1)).by(CLICK).db(4.0),
                    n(-2.0, 0.95, C(3)).by(FALLS),
                ],
                &[
                    &[n(0.0, 0.14, S(0)).by(SLAP), n(0.16, 0.3, S(4)).by(PING)],
                    &[n(0.0, 0.14, S(1)).by(SLAP), n(0.16, 0.3, S(5)).by(PING)],
                    &[n(0.0, 0.14, S(2)).by(SLAP), n(0.16, 0.3, S(6)).by(PING)],
                    &[n(0.0, 0.14, S(3)).by(SLAP), n(0.16, 0.3, S(7)).by(PING)],
                    &[n(0.0, 0.14, S(4)).by(SLAP), n(0.16, 0.8, S(8)).by(PING)],
                ],
            ),
            // TILT: a shove, a harder one; it creaks over; and it is off, like that; the page falls flat again
            own(
                &[
                    n(-4.0, 0.3, C(-1)).by(SLAP),
                    n(-3.0, 0.3, C(-1)).by(SLAP).db(3.0),
                    n(-2.5, 1.9, C(1)).by(&[Way::Tech(Technique::Growl), Way::Slide(-500.0)]),
                ],
                &[&[n(0.0, 0.2, C(0)).with(&[C(-1)]).by(CUT)]],
            )
            .stays(&[n(2.25, 0.3, C(0)).by(SLAP)])
            .band(&[(0.4, 2.0, -16.0)]),
        ],
    ),
    row(
        "SOPRILLO SAX",
        [
            // Run rings: a live wire goes round and round; all the lamps; and the fuse: tink
            own(
                &[
                    n(-4.0, 0.9, C(0)).by(FLUTTER).db(-4.0),
                    n(-3.0, 0.9, C(1)).by(FLUTTER).db(-3.0),
                    n(-2.0, 0.45, C(0)).by(TRILL),
                    n(-1.5, 0.45, C(1)).by(TRILL),
                    n(-1.0, 0.45, C(2)).by(TRILL),
                ],
                &[&[n(0.0, 0.9, C(0)).by(TRILL)]],
            )
            .act(&[n(1.25, 0.12, C(3)).by(STOP), n(2.0, 0.8, C(-1)).by(SAGS).db(-3.0)]),
            // YOUR OWN SIZE: a rubber band swung round; it pulls tight, and tighter; and smaller, and smaller
            own(
                &[
                    n(-4.0, 0.95, C(0)).by(LASSO),
                    n(-3.0, 0.95, C(1)).by(LASSO),
                    n(-2.0, 1.45, C(2)).by(RISES),
                ],
                &[&[n(0.0, 0.5, C(1)).by(RUBBER)], &[n(0.0, 0.6, C(2)).by(RUBBER)]],
            )
            .stays(&[
                n(2.0, 0.35, C(3)).by(RUBBER).db(-3.0),
                n(2.75, 0.2, C(4)).by(STOP).db(-4.0),
            ]),
            // SMALL WORLD: a globe is shaken, and shaken; everything in it rattles
            own(
                &[
                    n(-3.5, 0.2, C(0)).by(FLUTTER),
                    n(-3.25, 0.2, C(2)).by(FLUTTER),
                    n(-3.0, 0.2, C(0)).by(FLUTTER),
                    n(-2.75, 0.2, C(2)).by(FLUTTER),
                    n(-2.5, 0.2, C(0)).by(FLUTTER),
                    n(-2.25, 0.2, C(2)).by(FLUTTER),
                    n(-1.0, 0.45, C(3)).by(FALLS),
                ],
                &[
                    &[
                        n(0.0, 0.14, C(3)).by(STOP),
                        n(0.16, 0.14, C(1)).by(STOP),
                        n(0.32, 0.14, C(2)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(1)).by(STOP),
                        n(0.16, 0.14, C(2)).by(STOP),
                        n(0.32, 0.14, C(0)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(2)).by(STOP),
                        n(0.16, 0.14, C(0)).by(STOP),
                        n(0.32, 0.14, C(1)).by(STOP),
                    ],
                    &[
                        n(0.0, 0.14, C(0)).by(STOP),
                        n(0.16, 0.14, C(1)).by(STOP),
                        n(0.32, 0.5, C(-1)).by(SAGS),
                    ],
                ],
            )
            .stays(&[n(2.5, 1.2, C(4)).by(FALLS).db(-6.0)]),
            // 33 CENTIMETRES: a ruler is bent over the edge, further, further; and let go: brrrr
            own(
                &[
                    n(-4.0, 0.4, C(0)).by(CREAKS),
                    n(-3.5, 0.9, C(1)).by(CREAKS),
                    n(-2.5, 0.45, C(2)).by(CREAKS),
                    n(-2.0, 1.45, C(3)).by(CREAKS),
                ],
                &[&[n(0.0, 2.0, C(2)).by(RULER)]],
            ),
        ],
    ),
    row(
        "SUB-CONTRABASS SAX",
        [
            // 26 Hertz: it hums; flop, flop, and flop on top; it breathes there; and it cracks
            own(
                &[
                    n(-4.0, 1.8, C(1)).by(COMES),
                    n(-2.0, 0.4, C(3)).by(SLAP),
                    n(-1.0, 0.4, C(2)).by(SLAP),
                ],
                &[&[n(0.0, 0.17, C(1)).by(SLAP), n(0.2, 0.7, C(-1)).with(&[C(2)])]],
            )
            .act(&[
                n(1.0, 0.7, C(1)).by(GOES),
                n(2.0, 0.7, C(1)).by(GOES),
                n(3.0, 0.7, C(1)).by(GOES),
            ])
            .off(&[n(0.0, 1.0, C(0)).with(&[C(3)]).by(SPLAT)]),
            // 13 METRES: a tape measure: zip, zip, and out; thwack; and it all runs home, and snaps shut
            own(
                &[
                    n(-4.0, 0.15, C(3)).by(SLAP),
                    n(-3.5, 0.4, C(1)).by(RISES),
                    n(-3.0, 0.4, C(2)).by(RISES),
                    n(-1.0, 0.48, C(3)).by(RISES),
                ],
                &[&[n(0.0, 0.8, C(2)).by(&[Way::Tech(Technique::Slap), Way::Wobble(70.0, 12.0)])]],
            )
            .stays(&[n(1.0, 0.48, C(4)).by(HOME), n(1.5, 0.3, C(2)).by(SLAP)]),
            // WORLD RECORD: it is stood up, a sash, a rosette; it creaks, and creaks; and timber
            own(
                &[
                    n(-4.0, 0.25, C(1)).by(STAC),
                    n(-3.5, 0.25, C(2)).by(STAC),
                    n(-3.0, 0.25, C(3)).by(STAC),
                    n(-2.5, 0.45, C(3)).by(CREAKS),
                    n(-2.0, 0.45, C(3)).by(CREAKS),
                    n(-1.5, 0.95, C(3)).by(&[Way::Tech(Technique::Growl), Way::Slide(-700.0)]),
                ],
                &[&[
                    n(0.0, 0.4, C(0)).with(&[C(3)]).by(SLAP),
                    n(0.5, 1.6, L(0)).with(&[C(1)]).by(GROWL),
                ]],
            ),
            // 164 YEARS: a folded paper, and another fold, and another; parts fall out of it; it is so old
            own(
                &[
                    n(-4.0, 0.5, C(2)).by(AIR).db(3.0),
                    n(-3.0, 0.3, C(3)).by(SLAP),
                    n(-2.0, 0.3, C(2)).by(SLAP),
                    n(-1.0, 0.3, C(1)).by(SLAP),
                ],
                &[&[
                    n(0.0, 0.15, C(2)).by(SLAP),
                    n(0.17, 0.15, C(3)).by(SLAP),
                    n(0.34, 0.15, C(2)).by(SLAP),
                    n(0.5, 0.2, C(0)).by(SLAP),
                ]],
            )
            .act(&[
                n(1.25, 0.2, C(3)).by(SLAP),
                n(1.75, 0.2, C(2)).by(SLAP),
                n(2.25, 0.2, C(1)).by(SLAP),
                n(2.75, 0.2, C(0)).by(SLAP),
                n(3.0, 0.12, C(4)).by(CLICK),
                n(3.17, 0.12, C(3)).by(CLICK),
                n(3.4, 0.5, C(1)).by(SIGH),
            ])
            .off(&[n(0.0, 1.8, L(0)).with(&[C(1), C(3)]).by(GROWL)]),
        ],
    ),
];
