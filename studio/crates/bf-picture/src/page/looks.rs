//! How Bar Fight's shots look (design 5.4, SL2): each fighter's shot is an ink-drawn shape ([`Glyph`]) in the
//! fighter's colour with an ink edge, flying with a trail ([`Trail`]), each look echoing its attack in Appendix A
//! ([`shot_look`]): Trumpet's three note blasts, Bass Trumpet's spinning hammer, Synth's patch cable.
//!
//! Here too is the ink the page's things are drawn in: crisp pixel shapes (`bold::px`) with an edge of the page's own
//! ink ([`INK`](super::INK)), every size in screen pixels.

use bf_core::dmath;

use super::{INK, PAPER};
use crate::bold::pale;
use crate::bold::px;
use crate::camera::V3;
use crate::img::Rgb8;

/// The page's ink as a drawing colour.
pub(crate) const INK_COL: V3 = col(INK);
/// The paper as a drawing colour.
pub(crate) const PAPER_COL: V3 = col(PAPER);

/// Ice: a frozen ball's outline and the shards a freeze throws off.
pub(crate) const ICE: V3 = [196.0, 232.0, 248.0];

/// A colour of bytes as a drawing colour.
pub(crate) const fn col(c: [u8; 3]) -> V3 {
    [c[0] as f64, c[1] as f64, c[2] as f64]
}

/// An ink-drawn shot shape. Each is drawn about its middle, about two of its sizes across ([`draw_glyph`]); the
/// shapes that point (a bolt, a lance, a flame) face the way they fly, the rest stand upright.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Glyph {
    /// A note head.
    NoteHead,
    /// An eighth note: head, stem and flag.
    Eighth,
    /// Two eighth notes beamed.
    Beamed,
    /// A five-point star.
    Star,
    /// A lightning bolt.
    Bolt,
    /// A ring.
    Ring,
    /// A ball with a shine: a cannonball, a wrecking ball.
    Disc,
    /// A curved blade: a bow's arc.
    Blade,
    /// A hammer.
    Hammer,
    /// A plunger's cup.
    Cup,
    /// A derby hat.
    Hat,
    /// A leaf or a feather.
    Leaf,
    /// A flame.
    Flame,
    /// A bubble.
    Bubble,
    /// A wave.
    Wave,
    /// Piano keys.
    Key,
    /// A record.
    Record,
    /// A four-point spark.
    Spark,
    /// A lance.
    Lance,
    /// A drill bit.
    Drill,
    /// A snake.
    Snake,
    /// An anchor.
    Anchor,
    /// A guitar pick.
    Pick,
    /// A mallet.
    Mallet,
    /// A drumstick.
    Stick,
    /// A patch cable's plug.
    Plug,
    /// An organ pipe.
    Pipe,
    /// A chord: three note heads on a stem.
    Chord,
    /// A tuning fork.
    Fork,
    /// A bagpipe's bag.
    Bag,
    /// A kettle drum.
    Kettle,
    /// Bellows.
    Bellows,
    /// A hornet.
    Hornet,
    /// A coil.
    Coil,
    /// A cloud of fog.
    Cloud,
    /// A brass bell.
    Bell,
    /// A quarter rest.
    Rest,
    /// Strings.
    Strings,
    /// A drum seen from its head.
    Drum,
}

/// What a shot leaves behind it as it flies.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Trail {
    /// Nothing.
    None,
    /// A streak along its way.
    Line,
    /// A dashed line along its way.
    Dashes,
    /// Dots along its way.
    Dots,
    /// Little notes along its way.
    Notes,
    /// Sparks along its way.
    Sparks,
    /// Puffs of smoke along its way.
    Smoke,
    /// A squiggle about its way.
    Wave,
    /// Sound rings behind it.
    Ripples,
    /// A live wire: a zigzag along its way.
    Zigzag,
    /// A cable all the way back to where it left.
    Cable,
    /// Chain links along its way.
    Chain,
}

/// A fighter's shot as it flies (design 5.4, SL2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShotLook {
    /// Its shape.
    pub glyph: Glyph,
    /// How far it reaches from its middle, in page units (a ball's radius is 22): most reach 13 to 16.
    pub size: f64,
    /// What it leaves behind it.
    pub trail: Trail,
    /// How fast it spins, in turns a second; 0 keeps it facing its way (or upright).
    pub spin: f64,
    /// How many fly one behind the other, an eighth apart: a burst's shots, landing on the eighths of its hits.
    pub count: u8,
}

impl ShotLook {
    const fn of(glyph: Glyph, size: f64, trail: Trail, spin: f64, count: u8) -> ShotLook {
        ShotLook {
            glyph,
            size,
            trail,
            spin,
            count,
        }
    }
}

/// Every fighter's look, by roster key, in Appendix A's order: each echoes its attack.
const LOOKS: [(&str, ShotLook); 49] = {
    use Glyph as G;
    use Trail as T;
    [
        // three quick blasts: three notes, an eighth apart
        ("TRUMPET", ShotLook::of(G::Eighth, 13.0, T::Line, 0.0, 3)),
        // the plunger mute, which sticks
        ("CORNET", ShotLook::of(G::Cup, 14.0, T::Dashes, 0.0, 1)),
        // a gust of wingbeats
        ("FLUGELHORN", ShotLook::of(G::Leaf, 13.0, T::Wave, 0.0, 1)),
        // the hammer, thrown spinning, out and back
        ("BASS TRUMPET", ShotLook::of(G::Hammer, 15.0, T::Dashes, 2.5, 1)),
        // the slapback's echo rings
        ("MELLOPHONE", ShotLook::of(G::Ring, 12.0, T::Ripples, 0.0, 1)),
        ("HORN", ShotLook::of(G::Flame, 15.0, T::Smoke, 0.0, 1)),
        ("TROMBONE", ShotLook::of(G::Lance, 18.0, T::Line, 0.0, 1)),
        // the bell's big sound blast
        ("TUBA", ShotLook::of(G::Bell, 16.0, T::Ripples, 0.0, 1)),
        // the comic cannonball
        ("EUPHONIUM", ShotLook::of(G::Disc, 13.0, T::Smoke, 0.0, 1)),
        // a chord of three
        ("BARITONE HORN", ShotLook::of(G::Chord, 15.0, T::Line, 0.0, 1)),
        ("SOUSAPHONE", ShotLook::of(G::Drill, 15.0, T::Dashes, 3.0, 1)),
        // the keyed serpent
        ("OPHICLEIDE", ShotLook::of(G::Snake, 16.0, T::Wave, 0.0, 1)),
        // the crystal cobra
        ("FLUTE", ShotLook::of(G::Snake, 14.0, T::Sparks, 0.0, 1)),
        // a piercing note
        ("PICCOLO", ShotLook::of(G::NoteHead, 9.0, T::Line, 0.0, 1)),
        // one big step up
        ("CLARINET", ShotLook::of(G::Eighth, 13.0, T::Dots, 0.0, 1)),
        ("BASS CLARINET", ShotLook::of(G::Anchor, 15.0, T::Chain, 0.0, 1)),
        // the foghorn's wide beam
        ("CONTRABASS CLARINET", ShotLook::of(G::Cloud, 16.0, T::Smoke, 0.0, 1)),
        // the tuning A
        ("OBOE", ShotLook::of(G::Fork, 14.0, T::Wave, 0.0, 1)),
        // the swan, slow and gliding
        ("ENGLISH HORN", ShotLook::of(G::Leaf, 15.0, T::Line, 0.0, 1)),
        // tiptoe: small steps
        ("BASSOON", ShotLook::of(G::NoteHead, 11.0, T::Dots, 0.0, 1)),
        // pipes with bends
        ("CONTRABASSOON", ShotLook::of(G::Pipe, 14.0, T::Line, 0.0, 1)),
        ("BAGPIPES", ShotLook::of(G::Bag, 15.0, T::Smoke, 0.0, 1)),
        // the hornets home in
        ("SOPRANO SAX", ShotLook::of(G::Hornet, 12.0, T::Dots, 0.0, 1)),
        // the spotlight's beam
        ("ALTO SAX", ShotLook::of(G::Star, 14.0, T::Line, 0.0, 1)),
        // a volley
        ("TENOR SAX", ShotLook::of(G::Beamed, 14.0, T::Notes, 0.0, 1)),
        // the wrecking ball's swing
        ("BARI SAX", ShotLook::of(G::Disc, 16.0, T::Chain, 0.0, 1)),
        // the pad bumpers
        ("BASS SAX", ShotLook::of(G::Ring, 13.0, T::Dots, 0.0, 1)),
        // run rings on a live wire
        ("SOPRILLO SAX", ShotLook::of(G::Ring, 10.0, T::Zigzag, 0.0, 1)),
        // liquid lacquer
        ("SUB-CONTRABASS SAX", ShotLook::of(G::Bubble, 15.0, T::Wave, 0.0, 1)),
        // the bow's arc
        ("VIOLIN", ShotLook::of(G::Blade, 16.0, T::Line, 0.0, 1)),
        // counting rests
        ("VIOLA", ShotLook::of(G::Rest, 14.0, T::Dots, 0.0, 1)),
        // the embrace: holds on, then squeezes
        ("CELLO", ShotLook::of(G::Coil, 15.0, T::Wave, 0.0, 1)),
        // a walking line
        ("CONTRABASS", ShotLook::of(G::NoteHead, 13.0, T::Dots, 0.0, 1)),
        // the lever punch, slow and heavy
        ("OCTOBASS", ShotLook::of(G::Hammer, 17.0, T::Line, 0.0, 1)),
        // the strings
        ("HARP", ShotLook::of(G::Strings, 15.0, T::Notes, 0.0, 1)),
        // surf's up
        ("UKULELE", ShotLook::of(G::Wave, 15.0, T::Wave, 0.0, 1)),
        // the six-string rake: six lines
        ("ACOUSTIC", ShotLook::of(G::Strings, 13.0, T::Line, 0.0, 6)),
        // the lightning riff
        ("ELECTRIC", ShotLook::of(G::Bolt, 15.0, T::Zigzag, 0.0, 1)),
        // the pick, ricocheting
        ("BASS GUITAR", ShotLook::of(G::Pick, 12.0, T::Dashes, 2.0, 1)),
        // the drumhead's rings
        ("DRUMS", ShotLook::of(G::Ring, 13.0, T::Ripples, 0.0, 1)),
        // four quick sticks
        ("SNARE DRUM", ShotLook::of(G::Stick, 14.0, T::None, 3.0, 4)),
        // the steamroller, rolling through
        ("BASS DRUM", ShotLook::of(G::Drum, 16.0, T::Dashes, 1.5, 1)),
        // two kettles at once
        ("TIMPANI", ShotLook::of(G::Kettle, 15.0, T::Ripples, 0.0, 2)),
        // the mallets bounce
        ("MARIMBA", ShotLook::of(G::Mallet, 14.0, T::Dots, 2.0, 1)),
        // the piano roll
        ("PIANO", ShotLook::of(G::Key, 14.0, T::Notes, 0.0, 1)),
        // a beam from the pipes
        ("ORGAN", ShotLook::of(G::Pipe, 16.0, T::Line, 0.0, 1)),
        // the bellows bite
        ("ACCORDION", ShotLook::of(G::Bellows, 15.0, T::Wave, 0.0, 1)),
        // the patch cables, ball to ball
        ("SYNTH", ShotLook::of(G::Plug, 14.0, T::Cable, 0.0, 1)),
        // the record, scratched back and forth
        ("TURNTABLES", ShotLook::of(G::Record, 15.0, T::Dashes, 3.0, 1)),
    ]
};

/// The look of `fighter`'s shots (its roster key): one for each of the 49 fighters with a Bar Fight kit, each
/// echoing its attack in Appendix A; a plain note head for any other.
pub fn shot_look(fighter: &str) -> ShotLook {
    (LOOKS.iter()).find(|(name, _)| *name == fighter).map_or(
        ShotLook::of(Glyph::NoteHead, 12.0, Trail::Line, 0.0, 1),
        |&(_, look)| look,
    )
}

/// What a trap special leaves sitting on the ball it caught, by its name, where its words name a thing (Appendix B):
/// the derby hat, the held chord, the coils, the still pool, the buzzing cloud, the satellite, the waiting lacquer,
/// the shivering note, the hanging notes. `None` for any other: it sits as its fighter's shot.
pub(crate) fn trap_glyph(special: &str) -> Option<Glyph> {
    Some(match special {
        "DERBY HAT" => Glyph::Hat,
        "SUSPENSION" => Glyph::Chord,
        "CONSTRICT" => Glyph::Coil,
        "STILL WATER" | "164 YEARS" => Glyph::Bubble,
        "BUZZ OFF" => Glyph::Hornet,
        "SATELLITE" => Glyph::Star,
        "VIBRATO" => Glyph::NoteHead,
        "SUSTAIN" => Glyph::Beamed,
        _ => return None,
    })
}

/// What a part of a glyph is painted in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Paint {
    /// The fighter's colour.
    Body,
    /// The ink.
    Ink,
    /// The fighter's colour made pale: a shine.
    Pale,
}

/// A part of a glyph, in the glyph's own units (its size 1, x the way it faces, y down).
#[derive(Clone, Copy, Debug)]
enum Part {
    /// A filled polygon: its corners.
    Poly(&'static [[f64; 2]], Paint),
    /// A filled ellipse: its middle, its two half-axes and its turn (radians, clockwise).
    Oval([f64; 2], f64, f64, f64, Paint),
    /// A line from one end to the other, this wide.
    Line([f64; 2], [f64; 2], f64, Paint),
    /// Lines through the points, this wide.
    Stroke(&'static [[f64; 2]], f64, Paint),
    /// A ring: its middle, radius and width.
    Ring([f64; 2], f64, f64, Paint),
}

/// The quarter rest's stroke, in its own units: the zigzag down and the hook at its foot.
pub(crate) const REST: [[f64; 2]; 7] = [
    [-0.22, -1.0],
    [0.22, -0.5],
    [-0.14, -0.1],
    [0.24, 0.3],
    [-0.08, 0.46],
    [-0.26, 0.72],
    [-0.04, 0.98],
];

/// The parts of the glyph `g`, drawn in order.
fn parts(g: Glyph) -> &'static [Part] {
    use Paint::{Body, Ink, Pale};
    use Part::{Line, Oval, Poly, Ring, Stroke};
    const TILT: f64 = -0.35;
    match g {
        Glyph::NoteHead => &[Oval([0.0, 0.0], 1.0, 0.68, TILT, Body)],
        Glyph::Eighth => &[
            Oval([-0.3, 0.55], 0.56, 0.38, TILT, Body),
            Line([0.2, 0.5], [0.2, -0.95], 0.17, Body),
            Poly(&[[0.2, -0.95], [0.64, -0.52], [0.58, -0.3], [0.2, -0.6]], Body),
        ],
        Glyph::Beamed => &[
            Oval([-0.6, 0.62], 0.38, 0.27, TILT, Body),
            Oval([0.4, 0.62], 0.38, 0.27, TILT, Body),
            Line([-0.3, 0.58], [-0.3, -0.7], 0.14, Body),
            Line([0.7, 0.58], [0.7, -0.7], 0.14, Body),
            Poly(&[[-0.37, -0.92], [0.77, -0.92], [0.77, -0.62], [-0.37, -0.62]], Body),
        ],
        Glyph::Star => &[Poly(
            &[
                [0.0, -1.0],
                [0.265, -0.364],
                [0.951, -0.309],
                [0.428, 0.139],
                [0.588, 0.809],
                [0.0, 0.45],
                [-0.588, 0.809],
                [-0.428, 0.139],
                [-0.951, -0.309],
                [-0.265, -0.364],
            ],
            Body,
        )],
        Glyph::Bolt => &[Poly(
            &[
                [-1.0, -0.45],
                [0.25, -0.22],
                [0.05, 0.0],
                [1.0, 0.45],
                [-0.25, 0.22],
                [-0.05, 0.0],
            ],
            Body,
        )],
        Glyph::Ring => &[Ring([0.0, 0.0], 0.72, 0.36, Body)],
        Glyph::Disc => &[
            Oval([0.0, 0.0], 0.92, 0.92, 0.0, Body),
            Oval([-0.32, -0.32], 0.26, 0.2, -0.8, Pale),
        ],
        Glyph::Blade => &[Poly(
            &[
                [-1.0, 0.25],
                [-0.6, -0.32],
                [0.0, -0.55],
                [0.6, -0.32],
                [1.0, 0.25],
                [0.55, -0.08],
                [0.0, -0.24],
                [-0.55, -0.08],
            ],
            Body,
        )],
        Glyph::Hammer => &[
            Line([-1.0, 0.0], [0.45, 0.0], 0.2, Body),
            Poly(&[[0.32, -0.62], [0.88, -0.62], [0.88, 0.62], [0.32, 0.62]], Body),
        ],
        Glyph::Cup => &[
            Line([-1.0, 0.0], [0.0, 0.0], 0.18, Body),
            Poly(
                &[
                    [0.0, -0.78],
                    [0.45, -0.62],
                    [0.76, -0.32],
                    [0.86, 0.0],
                    [0.76, 0.32],
                    [0.45, 0.62],
                    [0.0, 0.78],
                ],
                Body,
            ),
        ],
        Glyph::Hat => &[
            Oval([0.0, 0.5], 1.0, 0.22, 0.0, Body),
            Poly(
                &[
                    [-0.6, 0.48],
                    [-0.62, 0.0],
                    [-0.45, -0.45],
                    [0.0, -0.62],
                    [0.45, -0.45],
                    [0.62, 0.0],
                    [0.6, 0.48],
                ],
                Body,
            ),
            Line([-0.6, 0.3], [0.6, 0.3], 0.12, Ink),
        ],
        Glyph::Leaf => &[
            Poly(
                &[
                    [-1.0, 0.0],
                    [-0.4, -0.42],
                    [0.3, -0.46],
                    [1.0, 0.0],
                    [0.3, 0.46],
                    [-0.4, 0.42],
                ],
                Body,
            ),
            Line([-1.0, 0.0], [0.85, 0.0], 0.08, Ink),
        ],
        Glyph::Flame => &[
            Poly(
                &[
                    [1.0, 0.0],
                    [0.6, -0.5],
                    [0.0, -0.62],
                    [-0.5, -0.45],
                    [-1.0, -0.75],
                    [-0.7, -0.15],
                    [-1.0, 0.2],
                    [-0.5, 0.45],
                    [0.0, 0.62],
                    [0.6, 0.5],
                ],
                Body,
            ),
            Oval([0.35, 0.0], 0.36, 0.26, 0.0, Pale),
        ],
        Glyph::Bubble => &[
            Ring([0.0, 0.0], 0.8, 0.22, Body),
            Oval([-0.3, -0.32], 0.2, 0.13, -0.7, Pale),
        ],
        Glyph::Wave => &[Stroke(
            &[[-1.0, 0.3], [-0.5, -0.3], [0.0, 0.3], [0.5, -0.3], [1.0, 0.3]],
            0.3,
            Body,
        )],
        Glyph::Key => &[
            Poly(&[[-0.9, -0.9], [0.9, -0.9], [0.9, 0.9], [-0.9, 0.9]], Body),
            Line([-0.3, -0.9], [-0.3, 0.9], 0.08, Ink),
            Line([0.3, -0.9], [0.3, 0.9], 0.08, Ink),
            Poly(&[[-0.46, -0.9], [-0.14, -0.9], [-0.14, 0.1], [-0.46, 0.1]], Ink),
            Poly(&[[0.14, -0.9], [0.46, -0.9], [0.46, 0.1], [0.14, 0.1]], Ink),
        ],
        Glyph::Record => &[
            Oval([0.0, 0.0], 0.95, 0.95, 0.0, Ink),
            Ring([0.0, 0.0], 0.66, 0.07, Pale),
            Oval([0.0, 0.0], 0.36, 0.36, 0.0, Body),
            Oval([0.12, -0.12], 0.08, 0.08, 0.0, Ink),
        ],
        Glyph::Spark => &[Poly(
            &[
                [0.0, -1.0],
                [0.198, -0.198],
                [1.0, 0.0],
                [0.198, 0.198],
                [0.0, 1.0],
                [-0.198, 0.198],
                [-1.0, 0.0],
                [-0.198, -0.198],
            ],
            Body,
        )],
        Glyph::Lance => &[
            Poly(
                &[[1.0, 0.0], [0.3, -0.24], [-1.0, -0.12], [-1.0, 0.12], [0.3, 0.24]],
                Body,
            ),
            Line([-0.55, -0.38], [-0.55, 0.38], 0.16, Body),
        ],
        Glyph::Drill => &[
            Poly(&[[-0.6, -0.42], [-1.0, -0.42], [-1.0, 0.42], [-0.6, 0.42]], Body),
            Poly(&[[1.0, 0.0], [-0.6, -0.62], [-0.6, 0.62]], Body),
            Line([0.58, -0.24], [0.34, 0.36], 0.08, Ink),
            Line([0.14, -0.42], [-0.1, 0.5], 0.08, Ink),
            Line([-0.3, -0.52], [-0.5, 0.58], 0.08, Ink),
        ],
        Glyph::Snake => &[
            Stroke(
                &[[-1.0, 0.25], [-0.6, -0.25], [-0.15, 0.25], [0.3, -0.2], [0.68, 0.0]],
                0.3,
                Body,
            ),
            Oval([0.76, 0.0], 0.3, 0.24, 0.0, Body),
            Oval([0.84, -0.08], 0.07, 0.07, 0.0, Ink),
        ],
        Glyph::Anchor => &[
            Line([0.0, -0.8], [0.0, 0.78], 0.17, Body),
            Line([-0.45, -0.52], [0.45, -0.52], 0.15, Body),
            Ring([0.0, -0.86], 0.18, 0.1, Body),
            Stroke(
                &[[-0.76, 0.24], [-0.5, 0.64], [0.0, 0.86], [0.5, 0.64], [0.76, 0.24]],
                0.17,
                Body,
            ),
        ],
        Glyph::Pick => &[Poly(
            &[[-0.86, -0.75], [0.86, -0.75], [0.62, -0.1], [0.0, 0.96], [-0.62, -0.1]],
            Body,
        )],
        Glyph::Mallet => &[
            Line([-1.0, 0.0], [0.35, 0.0], 0.13, Body),
            Oval([0.6, 0.0], 0.4, 0.4, 0.0, Body),
        ],
        Glyph::Stick => &[
            Line([-1.0, 0.12], [0.78, -0.12], 0.17, Body),
            Oval([0.84, -0.13], 0.18, 0.15, 0.0, Body),
        ],
        Glyph::Plug => &[
            Line([-1.0, 0.0], [-0.6, 0.0], 0.17, Body),
            Poly(&[[-0.6, -0.32], [0.2, -0.32], [0.2, 0.32], [-0.6, 0.32]], Body),
            Line([0.2, 0.0], [0.95, 0.0], 0.15, Pale),
            Line([0.55, -0.13], [0.55, 0.13], 0.07, Ink),
        ],
        Glyph::Pipe => &[
            Poly(
                &[[-0.36, -1.0], [0.36, -1.0], [0.36, 0.55], [0.0, 0.96], [-0.36, 0.55]],
                Body,
            ),
            Line([-0.18, 0.28], [0.18, 0.28], 0.1, Ink),
        ],
        Glyph::Chord => &[
            Oval([-0.05, -0.62], 0.48, 0.32, TILT, Body),
            Oval([-0.05, 0.0], 0.48, 0.32, TILT, Body),
            Oval([-0.05, 0.62], 0.48, 0.32, TILT, Body),
            Line([0.4, 0.62], [0.4, -1.0], 0.12, Body),
        ],
        Glyph::Fork => &[
            Stroke(
                &[
                    [0.6, -0.95],
                    [0.6, 0.1],
                    [0.3, 0.4],
                    [-0.3, 0.4],
                    [-0.6, 0.1],
                    [-0.6, -0.95],
                ],
                0.18,
                Body,
            ),
            Line([0.0, 0.4], [0.0, 1.0], 0.22, Body),
        ],
        Glyph::Bag => &[
            Line([-0.4, -0.4], [-0.75, -1.0], 0.11, Ink),
            Line([0.0, -0.5], [0.1, -1.0], 0.11, Ink),
            Line([0.35, -0.4], [0.8, -0.86], 0.11, Ink),
            Oval([0.0, 0.1], 0.76, 0.62, 0.2, Body),
        ],
        Glyph::Kettle => &[
            Poly(
                &[
                    [-0.9, -0.3],
                    [0.9, -0.3],
                    [0.7, 0.35],
                    [0.3, 0.7],
                    [-0.3, 0.7],
                    [-0.7, 0.35],
                ],
                Body,
            ),
            Oval([0.0, -0.3], 0.9, 0.22, 0.0, Pale),
        ],
        Glyph::Bellows => &[
            Stroke(
                &[
                    [-1.0, -0.7],
                    [-0.6, 0.7],
                    [-0.2, -0.7],
                    [0.2, 0.7],
                    [0.6, -0.7],
                    [1.0, 0.7],
                ],
                0.2,
                Body,
            ),
            Line([-1.0, -0.82], [-1.0, 0.82], 0.2, Body),
            Line([1.0, -0.82], [1.0, 0.82], 0.2, Body),
        ],
        Glyph::Hornet => &[
            Oval([-0.05, -0.55], 0.3, 0.18, -0.5, Pale),
            Poly(&[[-0.7, -0.08], [-1.0, 0.0], [-0.7, 0.08]], Ink),
            Oval([0.0, 0.0], 0.7, 0.4, 0.0, Body),
            Line([-0.15, -0.38], [-0.15, 0.38], 0.12, Ink),
            Line([0.2, -0.36], [0.2, 0.36], 0.12, Ink),
        ],
        Glyph::Coil => &[Stroke(
            &[
                [0.0, -0.95],
                [0.374, -0.839],
                [0.66, -0.594],
                [0.814, -0.265],
                [0.82, 0.086],
                [0.687, 0.397],
                [0.448, 0.617],
                [0.152, 0.715],
                [-0.146, 0.685],
                [-0.393, 0.541],
                [-0.552, 0.319],
                [-0.603, 0.063],
                [-0.547, -0.178],
                [-0.404, -0.364],
                [-0.208, -0.468],
                [0.0, -0.481],
                [0.183, -0.411],
                [0.311, -0.28],
                [0.369, -0.12],
                [0.354, 0.037],
                [0.281, 0.163],
                [0.173, 0.238],
            ],
            0.17,
            Body,
        )],
        Glyph::Cloud => &[
            Oval([-0.45, 0.15], 0.5, 0.4, 0.0, Body),
            Oval([0.15, -0.15], 0.56, 0.48, 0.0, Body),
            Oval([0.55, 0.2], 0.42, 0.35, 0.0, Body),
        ],
        Glyph::Bell => &[
            Poly(
                &[
                    [-1.0, -0.12],
                    [0.2, -0.2],
                    [0.6, -0.46],
                    [0.9, -0.9],
                    [0.9, 0.9],
                    [0.6, 0.46],
                    [0.2, 0.2],
                    [-1.0, 0.12],
                ],
                Body,
            ),
            Line([0.9, -0.88], [0.9, 0.88], 0.12, Pale),
        ],
        Glyph::Rest => &[Stroke(&REST, 0.24, Body)],
        Glyph::Strings => &[
            Line([-0.9, -0.5], [0.9, -0.5], 0.13, Body),
            Line([-0.9, 0.0], [0.9, 0.0], 0.13, Body),
            Line([-0.9, 0.5], [0.9, 0.5], 0.13, Body),
            Line([0.6, -0.72], [0.6, 0.72], 0.15, Ink),
        ],
        Glyph::Drum => &[
            Oval([0.0, 0.0], 0.92, 0.92, 0.0, Body),
            Ring([0.0, 0.0], 0.62, 0.1, Ink),
            Line([-0.62, 0.0], [0.62, 0.0], 0.08, Ink),
            Line([0.0, -0.62], [0.0, 0.62], 0.08, Ink),
        ],
    }
}

/// Whether the glyph faces the way it flies (its x along the way); the rest stand upright.
pub(crate) fn faces_its_way(g: Glyph) -> bool {
    matches!(
        g,
        Glyph::Bolt
            | Glyph::Blade
            | Glyph::Hammer
            | Glyph::Cup
            | Glyph::Leaf
            | Glyph::Flame
            | Glyph::Wave
            | Glyph::Lance
            | Glyph::Drill
            | Glyph::Snake
            | Glyph::Mallet
            | Glyph::Stick
            | Glyph::Plug
            | Glyph::Hornet
            | Glyph::Bell
            | Glyph::Strings
    )
}

/// Where and how a glyph is drawn on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pose {
    /// Its middle.
    pub c: (f64, f64),
    /// How far it reaches from its middle, in pixels.
    pub size: f64,
    /// Its turn, in radians clockwise.
    pub turn: f64,
    /// Whether it is mirrored top to bottom before it turns: a shape that faces its way, flying leftward, keeps its top
    /// up.
    pub flip: bool,
}

impl Pose {
    /// Upright at `c`, `size` pixels from its middle to its edge.
    pub(crate) fn at(c: (f64, f64), size: f64) -> Pose {
        Pose {
            c,
            size,
            turn: 0.0,
            flip: false,
        }
    }

    /// Facing the way `heading` (radians clockwise from the right), its top kept up.
    pub(crate) fn facing(c: (f64, f64), size: f64, heading: f64) -> Pose {
        Pose {
            c,
            size,
            turn: heading,
            flip: dmath::cos(heading) < 0.0,
        }
    }
}

/// Draws the glyph `g` on `img` as `pose` says, in `col` with an ink edge a pixel wide, at strength `a`: every part's
/// edge in ink first, then every part in its paint, so the parts join cleanly.
pub(crate) fn draw_glyph(img: &mut Rgb8, g: Glyph, pose: Pose, col: V3, a: f64) {
    let Pose { c, size, turn, flip } = pose;
    if !(size > 0.0 && size.is_finite() && c.0.is_finite() && c.1.is_finite() && turn.is_finite()) || a <= 0.0 {
        return;
    }
    let (cos, sin) = (dmath::cos(turn), dmath::sin(turn));
    let mirror = if flip { -1.0 } else { 1.0 };
    let at = |[u, v]: [f64; 2]| {
        let v = v * mirror;
        (c.0 + size * (u * cos - v * sin), c.1 + size * (u * sin + v * cos))
    };
    let oval = |m: [f64; 2], rx: f64, ry: f64, rot: f64, grow: f64| -> Vec<(f64, f64)> {
        let (rx, ry) = (rx + grow / size, ry + grow / size);
        let (rc, rs) = (dmath::cos(rot), dmath::sin(rot));
        (0..20)
            .map(|k| {
                let th = f64::from(k) * dmath::TAU / 20.0;
                let (u, v) = (rx * dmath::cos(th), ry * dmath::sin(th));
                at([m[0] + u * rc - v * rs, m[1] + u * rs + v * rc])
            })
            .collect()
    };
    let paint = |p: Paint| match p {
        Paint::Body => col,
        Paint::Ink => INK_COL,
        Paint::Pale => pale(col),
    };
    let parts = parts(g);
    // the ink edge round every part not drawn in ink
    for part in parts {
        match *part {
            Part::Poly(pts, p) if p != Paint::Ink => {
                let ring: Vec<(f64, f64)> = pts.iter().map(|&q| at(q)).collect();
                ink_edge(img, &ring, a);
            }
            Part::Oval(m, rx, ry, rot, p) if p != Paint::Ink => px::poly(img, &oval(m, rx, ry, rot, 1.0), INK_COL, a),
            Part::Line(p0, p1, w, p) if p != Paint::Ink => px::line(img, at(p0), at(p1), w * size + 2.0, INK_COL, a),
            Part::Stroke(pts, w, p) if p != Paint::Ink => {
                let pts: Vec<(f64, f64)> = pts.iter().map(|&q| at(q)).collect();
                px::polyline(img, &pts, w * size + 2.0, INK_COL, a);
            }
            Part::Ring(m, r, w, p) if p != Paint::Ink => px::ring(img, at(m), r * size, w * size + 2.0, INK_COL, a),
            _ => {}
        }
    }
    for part in parts {
        match *part {
            Part::Poly(pts, p) => {
                let pts: Vec<(f64, f64)> = pts.iter().map(|&q| at(q)).collect();
                px::poly(img, &pts, paint(p), a);
            }
            Part::Oval(m, rx, ry, rot, p) => px::poly(img, &oval(m, rx, ry, rot, 0.0), paint(p), a),
            Part::Line(p0, p1, w, p) => px::line(img, at(p0), at(p1), (w * size).max(1.0), paint(p), a),
            Part::Stroke(pts, w, p) => {
                let pts: Vec<(f64, f64)> = pts.iter().map(|&q| at(q)).collect();
                px::polyline(img, &pts, (w * size).max(1.0), paint(p), a);
            }
            Part::Ring(m, r, w, p) => px::ring(img, at(m), r * size, (w * size).max(1.0), paint(p), a),
        }
    }
}

/// The ink a pixel round the polygon `pts`: the polygon in ink, and its outline two pixels wide.
fn ink_edge(img: &mut Rgb8, pts: &[(f64, f64)], a: f64) {
    px::poly(img, pts, INK_COL, a);
    let mut ring = pts.to_vec();
    ring.extend(pts.first());
    px::polyline(img, &ring, 2.4, INK_COL, a);
}

/// A filled polygon in `col` with an ink edge a pixel wide.
pub(crate) fn ink_poly(img: &mut Rgb8, pts: &[(f64, f64)], col: V3, a: f64) {
    ink_edge(img, pts, a);
    px::poly(img, pts, col, a);
}

/// A disc of radius `r` (screen pixels) round `c` in `col`, with an ink edge a pixel wide.
pub(crate) fn ink_disc(img: &mut Rgb8, c: (f64, f64), r: f64, col: V3, a: f64) {
    px::disc(img, c, r + 1.0, INK_COL, a);
    px::disc(img, c, r, col, a);
}

/// A ring of radius `r` and width `w` (screen pixels) round `c` in `col`, with an ink edge a pixel wide on both sides.
pub(crate) fn ink_ring(img: &mut Rgb8, c: (f64, f64), r: f64, w: f64, col: V3, a: f64) {
    px::ring(img, c, r, w + 2.0, INK_COL, a);
    px::ring(img, c, r, w, col, a);
}

/// A line `w` pixels wide in `col`, with an ink edge a pixel wide.
pub(crate) fn ink_line(img: &mut Rgb8, p: (f64, f64), q: (f64, f64), w: f64, col: V3, a: f64) {
    px::line(img, p, q, w + 2.0, INK_COL, a);
    px::line(img, p, q, w, col, a);
}

/// Lines `w` pixels wide through `pts` in `col`, with an ink edge a pixel wide (all the edge first).
pub(crate) fn ink_polyline(img: &mut Rgb8, pts: &[(f64, f64)], w: f64, col: V3, a: f64) {
    px::polyline(img, pts, w + 2.0, INK_COL, a);
    px::polyline(img, pts, w, col, a);
}

/// An arc of radius `r` and width `w` from the angle `a0` to `a1` (radians, clockwise from the right) in `col`, with
/// an ink edge.
#[allow(clippy::too_many_arguments)] // the arc's own numbers
pub(crate) fn ink_arc(img: &mut Rgb8, c: (f64, f64), r: f64, w: f64, a0: f64, a1: f64, col: V3, a: f64) {
    px::arc(img, c, r, w + 2.0, a0, a1, INK_COL, a);
    px::arc(img, c, r, w, a0, a1, col, a);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bf_barfight::kit::KITS;

    /// Every fighter with a kit has its own look, as many shots flying as its attack has hits (each lands on its own
    /// hit's eighth).
    #[test]
    fn every_kit_has_a_look() {
        for k in KITS.iter() {
            assert!(LOOKS.iter().any(|(name, _)| *name == k.fighter), "{}", k.fighter);
            assert_eq!(shot_look(k.fighter).count, k.attack.hits.max(1), "{}", k.fighter);
        }
        assert_eq!(shot_look("TRUMPET").count, 3);
        assert_eq!(shot_look("BASS TRUMPET").glyph, Glyph::Hammer);
        assert!(shot_look("BASS TRUMPET").spin > 0.0);
        assert_eq!(shot_look("SYNTH").trail, Trail::Cable);
        assert_eq!(shot_look("TARGET DUMMY").glyph, Glyph::NoteHead);
    }

    /// Every glyph draws something in its colour and in ink, at a small and a big size, turned or not.
    #[test]
    fn every_glyph_draws() {
        let col = [200.0, 40.0, 40.0];
        for &(_, look) in &LOOKS {
            for (size, turn) in [(4.0, 0.0), (14.0, 1.0)] {
                let mut img = Rgb8::filled(40, 40, &PAPER);
                let pose = Pose::facing((20.0, 20.0), size, turn * 3.0);
                draw_glyph(&mut img, look.glyph, pose, col, 1.0);
                let inked = img.data.chunks(3).filter(|p| p[0] < 60).count();
                let coloured = img.data.chunks(3).filter(|p| p == &[200, 40, 40]).count();
                assert!(inked > 0, "{:?} at {size}", look.glyph);
                assert!(
                    coloured > 0 || look.glyph == Glyph::Record,
                    "{:?} at {size}",
                    look.glyph
                );
            }
        }
    }
}
