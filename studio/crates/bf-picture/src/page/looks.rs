//! How Bar Fight's shots look (design 5.4, SL2): each fighter's shot is a shape ([`Glyph`]) flying with a trail
//! ([`Trail`]), each look echoing its attack in Appendix A ([`shot_look`]): Trumpet's three note blasts, Bass Trumpet's
//! spinning hammer, Synth's patch cable. In flight a shot is drawn in light (R66, the Bar Fight look plan): its glyph
//! white-hot inside and the fighter's colour at its rim and in a halo round it, its ink details cut dark through the
//! light ([`light_glyph`]), its trail as capsules of light ([`super::shots::light_trail`]).
//!
//! Here too are the page's two ways of drawing: in ink, crisp pixel shapes (`bold::px`) with an edge of the page's own
//! ink ([`INK`](super::INK)); and in light, added to the frame's picture before its clip ([`capsule`],
//! [`light_ring`], [`light_glyph`]). Every size is in screen pixels.

use bf_core::dmath;

use super::INK;
use crate::bold::pale;
use crate::bold::px;
use crate::camera::V3;
use crate::config::ss;
use crate::img::{Img, Rgb8};

/// The page's ink as a drawing colour.
pub(crate) const INK_COL: V3 = col(INK);

/// Ice's light: a frozen ball's rim and a freeze's burst.
pub(crate) const ICE: V3 = [196.0, 232.0, 248.0];
/// A crystal of ice ([`crystal`]): its half turned to the light, its half turned from it, and its dark edge.
pub(crate) const CRYSTAL: [V3; 3] = [[250.0, 254.0, 255.0], [160.0, 200.0, 240.0], [44.0, 60.0, 96.0]];
/// White-hot: the middle of a light (look spike 2's cores).
pub(crate) const WHITE_HOT: V3 = [255.0, 250.0, 235.0];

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
    /// A lyric plate: two bars of words on it.
    Lyric,
    /// A stage microphone, head down.
    Mic,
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
const LOOKS: [(&str, ShotLook); 50] = {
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
        // the karaoke line, a word at a time
        ("VOICE", ShotLook::of(G::Lyric, 15.0, T::Notes, 0.0, 1)),
    ]
};

/// The look of `fighter`'s shots (its roster key): one for each of the 50 fighters with a Bar Fight kit, each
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

/// What a crash special drops, by its name, where its words name a thing that is not its fighter's shot: the Voice's
/// microphone. `None` for any other: it drops its fighter's own shot.
pub(crate) fn crash_glyph(special: &str) -> Option<Glyph> {
    (special == "MIC DROP").then_some(Glyph::Mic)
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
        Glyph::Lyric => &[
            Poly(
                &[
                    [-0.78, -0.64],
                    [0.78, -0.64],
                    [0.94, -0.58],
                    [1.0, -0.42],
                    [1.0, 0.42],
                    [0.94, 0.58],
                    [0.78, 0.64],
                    [-0.78, 0.64],
                    [-0.94, 0.58],
                    [-1.0, 0.42],
                    [-1.0, -0.42],
                    [-0.94, -0.58],
                ],
                Body,
            ),
            Line([-0.6, -0.24], [0.6, -0.24], 0.18, Ink),
            Line([-0.6, 0.24], [0.1, 0.24], 0.18, Ink),
        ],
        Glyph::Mic => &[
            Poly(&[[-0.16, -1.0], [0.16, -1.0], [0.28, 0.0], [-0.28, 0.0]], Body),
            Line([0.0, -0.66], [0.0, -0.4], 0.12, Ink),
            Line([-0.3, 0.02], [0.3, 0.02], 0.08, Ink),
            Oval([0.0, 0.54], 0.46, 0.46, 0.0, Body),
            Line([-0.38, 0.15], [0.38, 0.15], 0.16, Body),
            Line([-0.3, 0.66], [0.12, 0.34], 0.06, Ink),
            Line([-0.12, 0.88], [0.34, 0.52], 0.06, Ink),
            Line([-0.12, 0.34], [0.3, 0.66], 0.06, Ink),
            Line([-0.34, 0.52], [0.12, 0.88], 0.06, Ink),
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
    /// Whether it is a big one, well over the size its fighter shoots it (a giant's, a falling one): in light it is
    /// drawn as a solid thing then ([`light_posed`]).
    pub big: bool,
}

impl Pose {
    /// Upright at `c`, `size` pixels from its middle to its edge.
    pub(crate) fn at(c: (f64, f64), size: f64) -> Pose {
        Pose {
            c,
            size,
            turn: 0.0,
            flip: false,
            big: false,
        }
    }

    /// Facing the way `heading` (radians clockwise from the right), its top kept up.
    pub(crate) fn facing(c: (f64, f64), size: f64, heading: f64) -> Pose {
        Pose {
            turn: heading,
            flip: dmath::cos(heading) < 0.0,
            ..Pose::at(c, size)
        }
    }

    /// A shot's that looks like `look`, at the picture time `p`: spinning at its spin, else facing the way it flies
    /// (`heading`) if its glyph faces its way, else upright.
    pub(crate) fn of_shot(look: ShotLook, c: (f64, f64), size: f64, heading: f64, p: f64) -> Pose {
        if look.spin != 0.0 {
            Pose {
                turn: look.spin * dmath::TAU * p,
                ..Pose::at(c, size)
            }
        } else if faces_its_way(look.glyph) {
            Pose::facing(c, size, heading)
        } else {
            Pose::at(c, size)
        }
    }
}

/// Draws the glyph `g` on `img` as `pose` says, in `col` with an ink edge a pixel wide, at strength `a`: every part's
/// edge in ink first, then every part in its paint, so the parts join cleanly.
pub(crate) fn draw_glyph<S: px::Surface + ?Sized>(img: &mut S, g: Glyph, pose: Pose, col: V3, a: f64) {
    let Pose {
        c, size, turn, flip, ..
    } = pose;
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
fn ink_edge<S: px::Surface + ?Sized>(img: &mut S, pts: &[(f64, f64)], a: f64) {
    px::poly(img, pts, INK_COL, a);
    let mut ring = pts.to_vec();
    ring.extend(pts.first());
    px::polyline(img, &ring, 2.4, INK_COL, a);
}

/// A ring of radius `r` and width `w` (screen pixels) round `c` in `col`, with an ink edge a pixel wide on both sides.
pub(crate) fn ink_ring(img: &mut Rgb8, c: (f64, f64), r: f64, w: f64, col: V3, a: f64) {
    px::ring(img, c, r, w + 2.0, INK_COL, a);
    px::ring(img, c, r, w, col, a);
}

/// A line's two ends on the screen.
pub(crate) type Seg = ((f64, f64), (f64, f64));

/// Adds `col` times `k` to the pixel `px`: light.
pub(crate) fn shine(px: &mut [f32], col: V3, k: f64) {
    for (o, c) in px.iter_mut().zip(col) {
        *o += (c * k) as f32;
    }
}

/// Mixes `col` into the pixel `px` by `k` (0 to 1): what stands before what the light falls on.
pub(crate) fn blend(px: &mut [f32], col: V3, k: f64) {
    for (o, c) in px.iter_mut().zip(col) {
        *o += ((c - f64::from(*o)) * k) as f32;
    }
}

/// A crystal of ice, drawn as every solid thing in the ring is, crisp with a dark edge: from the middle of its foot at
/// `foot` it points the way `dir` (a unit vector), `long` pixels to its tip and `half` to each side at its foot, its
/// half turned to the light (up on the left, as the balls' highlights) white and the other blue ([`CRYSTAL`]); as lit
/// as `room` says, at strength `k`.
pub(crate) fn crystal<S: px::Surface + ?Sized>(
    img: &mut S,
    foot: (f64, f64),
    dir: (f64, f64),
    (long, half): (f64, f64),
    room: f64,
    k: f64,
) {
    let at = |up: f64, out: f64| {
        let (u, v) = (up * long, out * half);
        (foot.0 + dir.0 * u - dir.1 * v, foot.1 + dir.1 * u + dir.0 * v)
    };
    // its shoulders, where it narrows to its tip
    let shoulder = |side: f64| at(0.6, 0.75 * side);
    let (tip, mid) = (at(1.0, 0.0), at(0.0, 0.0));
    let shape = [at(0.0, 1.0), shoulder(1.0), tip, shoulder(-1.0), at(0.0, -1.0)];
    let [lit, shade, edge] = CRYSTAL.map(|c| c.map(|v| v * room));
    px::polyline(img, &shape, 2.0, edge, 0.8 * k);
    px::poly(img, &shape, shade, k);
    let side = if 0.6 * dir.1 - 0.8 * dir.0 > 0.0 { 1.0 } else { -1.0 };
    px::poly(img, &[at(0.0, side), shoulder(side), tip, mid], lit, k);
}

/// Adds `col` times `k` to the pixel (`x`, `y`) of `arr`.
fn add(arr: &mut Img<f32>, x: usize, y: usize, col: V3, k: f64) {
    shine(arr.px_mut(x, y), col, k);
}

/// Calls `f` with each pixel of `arr` whose middle lies within `reach` of the screen point `c`, where that middle lies
/// from `c` (across and down) and how far.
pub(crate) fn around(arr: &mut Img<f32>, c: (f64, f64), reach: f64, mut f: impl FnMut(&mut [f32], (f64, f64), f64)) {
    let Some((x0, y0, x1, y1)) = cut(arr, c.0 - reach, c.1 - reach, c.0 + reach, c.1 + reach) else {
        return;
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= reach {
                f(arr.px_mut(x, y), (dx, dy), d);
            }
        }
    }
}

/// The pixels of `arr` round the box from (`x0`, `y0`) to (`x1`, `y1`) (screen pixels, any order of the corners'
/// sizes), cut to the picture: its first and last column and row; `None` where that is nothing.
fn cut(arr: &Img<f32>, x0: f64, y0: f64, x1: f64, y1: f64) -> Option<(usize, usize, usize, usize)> {
    if !(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        return None;
    }
    let (xa, ya) = (x0.floor().max(0.0), y0.floor().max(0.0));
    let (xb, yb) = (x1.ceil().min(arr.w as f64 - 1.0), y1.ceil().min(arr.h as f64 - 1.0));
    (xb >= xa && yb >= ya).then_some((xa as usize, ya as usize, xb as usize, yb as usize))
}

/// Adds a capsule of light to `arr` (look spike 2's `capsule`): each pixel `col` times `k` times how much of it lies
/// within `r` of the segment from `a` to `b` (its middle's distance, give or take half a pixel). Capsules add up where
/// they overlap.
pub(crate) fn capsule(arr: &mut Img<f32>, a: (f64, f64), b: (f64, f64), r: f64, col: V3, k: f64) {
    if !(r > 0.0 && k > 0.0) {
        return;
    }
    let reach = r + 1.0;
    let Some((x0, y0, x1, y1)) = cut(
        arr,
        a.0.min(b.0) - reach,
        a.1.min(b.1) - reach,
        a.0.max(b.0) + reach,
        a.1.max(b.1) + reach,
    ) else {
        return;
    };
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let long = vx * vx + vy * vy;
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
            let u = if long > 0.0 {
                ((dx * vx + dy * vy) / long).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (ex, ey) = (dx - u * vx, dy - u * vy);
            let c = (r + 0.5 - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0);
            if c > 0.0 {
                add(arr, x, y, col, k * c);
            }
        }
    }
}

/// Adds a tapering capsule of light to `arr`, as [`capsule`] adds one: `r` round from `a` to the share `from` of the
/// way to `b` (0 to 1), then narrowing evenly to `r thin` round at `b`, each pixel as much of `col` times `k` as lies
/// within that of the point across from it on the segment. One capsule, so no light adds up where pieces would meet.
#[allow(clippy::too_many_arguments)] // a taper's own numbers
pub(crate) fn taper(arr: &mut Img<f32>, a: (f64, f64), b: (f64, f64), r: f64, from: f64, thin: f64, col: V3, k: f64) {
    if k > 0.0 {
        tapered(arr, a, b, (r, from, thin), |px, c| shine(px, col, k * c));
    }
}

/// Mixes a stroke of `col` into `arr` by `k`, `r` pixels round at `a` and narrowing evenly to `r thin` round at `b`:
/// a needle of ice.
pub(crate) fn streak(arr: &mut Img<f32>, (a, b): Seg, r: f64, thin: f64, col: V3, k: f64) {
    if k > 0.0 {
        tapered(arr, a, b, (r, 0.0, thin), |px, c| blend(px, col, k * c));
    }
}

/// Calls `f` with each pixel of `arr` that some of the tapering capsule from `a` to `b` covers, and how much of the
/// pixel it covers: `r` round to the share `from` of the way, then narrowing evenly to `r thin` ([`taper`]).
fn tapered(
    arr: &mut Img<f32>,
    a: (f64, f64),
    b: (f64, f64),
    (r, from, thin): (f64, f64, f64),
    mut f: impl FnMut(&mut [f32], f64),
) {
    if r.is_nan() || r <= 0.0 {
        return;
    }
    let reach = r + 1.0;
    let Some((x0, y0, x1, y1)) = cut(
        arr,
        a.0.min(b.0) - reach,
        a.1.min(b.1) - reach,
        a.0.max(b.0) + reach,
        a.1.max(b.1) + reach,
    ) else {
        return;
    };
    let (vx, vy) = (b.0 - a.0, b.1 - a.1);
    let long = vx * vx + vy * vy;
    let from = from.clamp(0.0, 1.0);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - a.0, y as f64 + 0.5 - a.1);
            let u = if long > 0.0 {
                ((dx * vx + dy * vy) / long).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let ru = if u <= from || from >= 1.0 {
                r
            } else {
                r * (1.0 + (thin - 1.0) * (u - from) / (1.0 - from))
            };
            let (ex, ey) = (dx - u * vx, dy - u * vy);
            let c = (ru + 0.5 - (ex * ex + ey * ey).sqrt()).clamp(0.0, 1.0);
            if c > 0.0 {
                f(arr.px_mut(x, y), c);
            }
        }
    }
}

/// Adds a soft ring of light to `arr` (look spike 2's `light_ring`): round `c` at the radius `rad`, `col` times `k`
/// at its middle and falling off as `exp(-((d - rad) / w)^2)` across it; at radius 0, a soft spot.
pub(crate) fn light_ring(arr: &mut Img<f32>, c: (f64, f64), rad: f64, w: f64, col: V3, k: f64) {
    if !(w > 0.0 && k > 0.0 && rad >= 0.0) {
        return;
    }
    let reach = rad + 3.0 * w + 2.0;
    let Some((x0, y0, x1, y1)) = cut(arr, c.0 - reach, c.1 - reach, c.0 + reach, c.1 + reach) else {
        return;
    };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
            let u = ((dx * dx + dy * dy).sqrt() - rad) / w;
            let a = dmath::exp(-u * u);
            if a > 0.01 {
                add(arr, x, y, col, k * a);
            }
        }
    }
}

/// How a glyph in light falls off at its edges, in pixels, for a glyph `size` pixels from its middle to its edge
/// ([`Edges::of`]).
struct Edges {
    /// How far inside its edge a part turns white-hot.
    ramp: f64,
    /// How far its halo of colour reaches outside its edge.
    halo: f64,
    /// How wide its faint glow of colour is outside its edge: [`GLOW`] of the colour falling as `exp(-(d / glow)^2)`
    /// `d` pixels out.
    glow: f64,
    /// How far past an ink part's own edge it cuts the colour, and the white.
    cut: f64,
    cut_hot: f64,
    /// How far to each side of an ink part's edge its line runs where it lies on nothing lit.
    line: f64,
}

impl Edges {
    /// The edges of a glyph `size` pixels from its middle to its edge: its ramp, halo and glow grow with it up to 1.6,
    /// 3 and 6 pixels, never under 0.6, 1.5 and 1.5; an ink part cuts a margin of up to a pixel round it in the colour
    /// and two in the white, less on a small glyph.
    fn of(size: f64) -> Edges {
        let small = (size / 24.0).clamp(0.4, 1.0);
        Edges {
            ramp: (0.065 * size).clamp(0.6, 1.6),
            halo: (0.12 * size).clamp(1.5, 3.0),
            glow: (0.35 * size).clamp(1.5, 6.0),
            cut: small,
            cut_hot: 2.0 * small,
            line: 1.0,
        }
    }
}

/// How strong an ink part's line is where it lies on nothing lit, a share of the glyph's colour.
const INK_LINE: f64 = 0.8;
/// How strong a glyph's faint glow is at its edge, a share of its colour: under a fifth, so it tints what lies round
/// the glyph without blurring the glyph's shape.
const GLOW: f64 = 0.19;
/// A big glyph in light ([`Pose::big`]): how far inside its edge a part turns white-hot, a share of the glyph's size,
/// and how much of what lies under it it hides.
const BIG: (f64, f64) = (0.8, 0.9);

/// The distance from `p` to the segment from `a` to `b`.
fn seg_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (vx, vy) = (b[0] - a[0], b[1] - a[1]);
    let (dx, dy) = (p[0] - a[0], p[1] - a[1]);
    let long = vx * vx + vy * vy;
    let u = if long > 0.0 {
        ((dx * vx + dy * vy) / long).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let (ex, ey) = (dx - u * vx, dy - u * vy);
    (ex * ex + ey * ey).sqrt()
}

/// The signed distance from `p` to the polygon `pts` (negative inside it, by the even-odd rule).
fn poly_dist(pts: &[[f64; 2]], p: [f64; 2]) -> f64 {
    let (mut d, mut inside) = (f64::INFINITY, false);
    for (i, &a) in pts.iter().enumerate() {
        let b = pts[(i + 1) % pts.len()];
        d = d.min(seg_dist(p, a, b));
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            inside = !inside;
        }
    }
    if inside { -d } else { d }
}

/// The signed distance from `p` to the ellipse round `m` with the half-axes `rx` and `ry`, turned `rot` (radians,
/// clockwise): negative inside it. Exact for a circle, and near the edge of any ellipse (Inigo Quilez's bound).
fn oval_dist(p: [f64; 2], m: [f64; 2], rx: f64, ry: f64, rot: f64) -> f64 {
    let (rc, rs) = (dmath::cos(rot), dmath::sin(rot));
    let (dx, dy) = (p[0] - m[0], p[1] - m[1]);
    let (qx, qy) = (dx * rc + dy * rs, -dx * rs + dy * rc);
    let k0 = ((qx / rx) * (qx / rx) + (qy / ry) * (qy / ry)).sqrt();
    let k1 = ((qx / (rx * rx)) * (qx / (rx * rx)) + (qy / (ry * ry)) * (qy / (ry * ry))).sqrt();
    if k1 > 0.0 { k0 * (k0 - 1.0) / k1 } else { -rx.min(ry) }
}

/// How far the pixel at `p` (in the glyph's own units) lies outside the part, in pixels at `size` (negative inside
/// it): its lines as wide as [`draw_glyph`] draws them, a pixel at the least.
fn part_dist(part: &Part, p: [f64; 2], size: f64) -> f64 {
    let half = |w: f64| (w * size).max(1.0) / 2.0;
    match *part {
        Part::Poly(pts, _) => poly_dist(pts, p) * size,
        Part::Oval(m, rx, ry, rot, _) => oval_dist(p, m, rx, ry, rot) * size,
        Part::Line(p0, p1, w, _) => seg_dist(p, p0, p1) * size - half(w),
        Part::Stroke(pts, w, _) => {
            (pts.windows(2))
                .map(|ab| seg_dist(p, ab[0], ab[1]))
                .fold(f64::INFINITY, f64::min)
                * size
                - half(w)
        }
        Part::Ring(m, r, w, _) => {
            let d = ((p[0] - m[0]) * (p[0] - m[0]) + (p[1] - m[1]) * (p[1] - m[1])).sqrt();
            (d - r).abs() * size - half(w)
        }
    }
}

/// What a part is painted in.
fn paint_of(part: &Part) -> Paint {
    match *part {
        Part::Poly(_, p) | Part::Oval(.., p) | Part::Line(.., p) | Part::Stroke(.., p) | Part::Ring(.., p) => p,
    }
}

/// From a screen pixel's middle to the own units of a glyph posed as `pose` says.
fn into_glyph(pose: Pose) -> impl Fn(usize, usize) -> [f64; 2] {
    let Pose {
        c, size, turn, flip, ..
    } = pose;
    let (cos, sin) = (dmath::cos(turn), dmath::sin(turn));
    let mirror = if flip { -1.0 } else { 1.0 };
    move |x, y| {
        let (dx, dy) = (x as f64 + 0.5 - c.0, y as f64 + 0.5 - c.1);
        [(dx * cos + dy * sin) / size, (-dx * sin + dy * cos) / size * mirror]
    }
}

/// Adds the glyph `g` in light to `arr` (R66): upright at `c`, `size_px` pixels from its middle to its edge, turned
/// `spin` radians clockwise, in `col` at strength `k` ([`light_posed`]).
pub(crate) fn light_glyph(arr: &mut Img<f32>, glyph: Glyph, c: (f64, f64), size_px: f64, spin: f64, col: V3, k: f64) {
    let pose = Pose {
        turn: spin,
        ..Pose::at(c, size_px)
    };
    light_posed(arr, glyph, pose, col, k);
}

/// Adds the glyph `g` in light to `arr` as `pose` says, in `col` at strength `k`: its parts in order, each part not in
/// ink a light (white-hot inside, ramping in from its edge; `col` to its edge, in a halo round it and a faint glow
/// beyond), each part in ink a cut through the light drawn before it (dark, with a margin round it, so its detail
/// reads), and where an ink part lies on nothing lit, its edge a line in `col`. A pixel gets `k (rim col + hot
/// WHITE_HOT)`.
///
/// Drawn so, a glyph well over the size its fighter shoots it would be white nearly to its edge and lose its colour,
/// its shine and its details in the light of the page under it. So a big one ([`Pose::big`]) is a solid thing in light
/// ([`BIG`]): it hides most of what lies under it, its white comes in over most of its size (its shine's as ever), and
/// it takes the colour's place instead of adding to it, `k (rim (1 - hot) col + hot WHITE_HOT)`: `col` toward its edge,
/// paler inward, its details dark.
pub(crate) fn light_posed(arr: &mut Img<f32>, g: Glyph, pose: Pose, col: V3, k: f64) {
    let Pose { c, size, turn, big, .. } = pose;
    if !(size > 0.0 && size.is_finite() && c.0.is_finite() && c.1.is_finite() && turn.is_finite()) || k <= 0.0 {
        return;
    }
    let e = Edges::of(size);
    let reach = 1.5 * size + e.halo.max(2.5 * e.glow) + 2.0;
    let Some((x0, y0, x1, y1)) = cut(arr, c.0 - reach, c.1 - reach, c.0 + reach, c.1 + reach) else {
        return;
    };
    let (parts, own) = (parts(g), into_glyph(pose));
    for y in y0..=y1 {
        for x in x0..=x1 {
            let p = own(x, y);
            let (mut hot, mut rim, mut body) = (0.0_f64, 0.0_f64, 0.0_f64);
            for part in parts {
                let d = part_dist(part, p, size);
                if paint_of(part) == Paint::Ink {
                    let under = rim;
                    hot *= 1.0 - (0.5 + e.cut_hot - d).clamp(0.0, 1.0);
                    rim *= 1.0 - (0.5 + e.cut - d).clamp(0.0, 1.0);
                    let line = (1.0 - d.abs() / e.line).clamp(0.0, 1.0) * (1.0 - under);
                    rim = rim.max(INK_LINE * line);
                } else {
                    let ramp = if big && paint_of(part) == Paint::Body {
                        BIG.0 * size
                    } else {
                        e.ramp
                    };
                    hot = hot.max(((0.5 - d) / ramp).clamp(0.0, 1.0));
                    let halo = if d <= 0.0 {
                        1.0
                    } else {
                        let (f, g) = ((1.0 - d / e.halo).max(0.0), d / e.glow);
                        let glow = if g < 2.5 { GLOW * dmath::exp(-g * g) } else { 0.0 };
                        (f * f).max(glow)
                    };
                    rim = rim.max(halo);
                    body = body.max((0.5 - d).clamp(0.0, 1.0));
                }
            }
            if big {
                for o in arr.px_mut(x, y) {
                    *o *= (1.0 - BIG.1 * body * k) as f32;
                }
                rim *= 1.0 - hot;
            }
            if hot > 0.0 || rim > 0.0 {
                let light: V3 = std::array::from_fn(|i| rim * col[i] + hot * WHITE_HOT[i]);
                add(arr, x, y, light, k);
            }
        }
    }
}

/// Darkens `arr` in the shadow of the glyph `g` posed as `pose` says ([`Pose`]): under its parts not in ink, its edge
/// going `soft` pixels to each side of theirs, by the share `by` a channel at the strength `k`.
pub(crate) fn shade_glyph(arr: &mut Img<f32>, g: Glyph, pose: Pose, soft: f64, by: V3, k: f64) {
    let Pose { c, size, .. } = pose;
    let reach = 1.5 * size + soft + 1.0;
    let Some((x0, y0, x1, y1)) = cut(arr, c.0 - reach, c.1 - reach, c.0 + reach, c.1 + reach) else {
        return;
    };
    let own = into_glyph(pose);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let p = own(x, y);
            let d = (parts(g).iter())
                .filter(|part| paint_of(part) != Paint::Ink)
                .map(|part| part_dist(part, p, size))
                .fold(f64::INFINITY, f64::min);
            let s = k * (1.0 - ss(-soft, soft, d));
            if s > 0.0 {
                for (o, by) in arr.px_mut(x, y).iter_mut().zip(by) {
                    *o *= (1.0 - s * by) as f32;
                }
            }
        }
    }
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

    /// Every glyph, each once.
    const ALL: [Glyph; 41] = {
        use Glyph as G;
        [
            G::NoteHead,
            G::Eighth,
            G::Beamed,
            G::Star,
            G::Bolt,
            G::Ring,
            G::Disc,
            G::Blade,
            G::Hammer,
            G::Cup,
            G::Hat,
            G::Leaf,
            G::Flame,
            G::Bubble,
            G::Wave,
            G::Key,
            G::Record,
            G::Spark,
            G::Lance,
            G::Drill,
            G::Snake,
            G::Anchor,
            G::Pick,
            G::Mallet,
            G::Stick,
            G::Plug,
            G::Pipe,
            G::Chord,
            G::Fork,
            G::Bag,
            G::Kettle,
            G::Bellows,
            G::Hornet,
            G::Coil,
            G::Cloud,
            G::Bell,
            G::Rest,
            G::Strings,
            G::Drum,
            G::Lyric,
            G::Mic,
        ]
    };

    /// Every glyph draws in light (R66): on black (64 x 64), each adds light, white-hot at its core (a channel at 235
    /// or more), and no two light the same pixels: of the pixels either lights (a channel over 40), fewer than 0.8
    /// both light.
    #[test]
    fn every_glyph_draws_in_light() {
        let col = [200.0, 40.0, 40.0];
        let lit: Vec<(Glyph, Vec<bool>)> = (ALL.iter())
            .map(|&g| {
                let mut arr: Img<f32> = Img::new(64, 64, 3);
                light_glyph(&mut arr, g, (32.0, 32.0), 24.0, 0.0, col, 1.0);
                let top = arr.data.iter().fold(0.0_f32, |a, &v| a.max(v));
                assert!(top >= 235.0, "{g:?}: its core reaches {top}");
                (g, arr.data.chunks(3).map(|p| p.iter().any(|&v| v > 40.0)).collect())
            })
            .collect();
        for (i, (a, on_a)) in lit.iter().enumerate() {
            for (b, on_b) in &lit[i + 1..] {
                let both = on_a.iter().zip(on_b).filter(|&(x, y)| *x && *y).count();
                let either = on_a.iter().zip(on_b).filter(|&(x, y)| *x || *y).count();
                assert!(
                    (both as f64) < 0.8 * either as f64,
                    "{a:?} and {b:?} light {both} of the same {either} pixels"
                );
            }
        }
    }
}
