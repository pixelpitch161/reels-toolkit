//! The powers as they strike (KA2, after the kit's `powers7`, `fxOf` and `powers9`): every fighter's own look, all
//! 49, from its row's "On the stage" line (docs/studio/stage-dive/powers.csv). Each shape has one drawing (how the
//! power travels and lands), and each fighter its own motif and colours on it: the Trumpet's three quick blasts, the
//! Bass Trumpet's hammer that comes back, the Mellophone's echo off the LED wall, the Flute's cobra round its corner,
//! the Ukulele's wave that wets, and so on ([`Motif`]). A special draws its form's own picture ([`super::specials`]).
//! What every push shows on top of it, whoever makes it, is in [`super::push`]. No words.
//!
//! The record does not keep where a power was aimed, so each strike is read back from what it did ([`Strike`]):
//! who it hit, from where, which way they went, and the squares it cracked, wet or walled.

use bf_core::dmath;
use bf_stagedive::kit::{Form, Level, Own, Shape, kit, tuned};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, TimedEvent, Turn, TurnPlay};
use bf_stagedive::stage::{Dir, Sq};
use bf_stagedive::time::TurnTimes;
use bf_stagedive::world::{MoveEnd, Moved};

use super::fighters::Fighters;
use super::fx::{Fx, Struck};
use super::geo::Geo;
use super::places::Places;
use super::shapes::{draw_pop, draw_strike};
use super::sheet::Sheet;
use super::show::Cue;
use super::{push, specials};
use crate::camera::V3;

/// A colour from its hex code.
pub(super) const fn hex(h: u32) -> V3 {
    [((h >> 16) & 255) as f64, ((h >> 8) & 255) as f64, (h & 255) as f64]
}

/// What a fighter's own power carries: one per fighter, named for the thing drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Motif {
    /// Trumpet: three quick blasts.
    Blasts,
    /// Cornet: the plunger that sticks and pops.
    Plunger,
    /// Flugelhorn: a soft gust of wings down three lines.
    Wings,
    /// Bass Trumpet: the hammer that comes back to its hand.
    Hammer,
    /// Mellophone: the echo off the LED wall.
    Echo,
    /// French Horn: the flame rolling through.
    Flame,
    /// Trombone: the slide lance.
    Lance,
    /// Tuba: the bell's shock all round.
    Bell,
    /// Euphonium: the mortar shell over heads.
    Shell,
    /// Baritone Horn: the chord's three notes.
    Triad,
    /// Sousaphone: the drill into the floor.
    Drill,
    /// Ophicleide: the keyed serpent coiling round.
    Serpent,
    /// Flute: the crystal cobra round its corner.
    Cobra,
    /// Piccolo: the tiny note down the whole line.
    Piercing,
    /// Clarinet: the twelfth jump.
    Twelfth,
    /// Bass Clarinet: the endpin planted.
    Endpin,
    /// Contrabass Clarinet: the foghorn rolling down the row.
    Foghorn,
    /// Oboe: the tuning A passed along.
    TuningA,
    /// English Horn: the swan gliding over.
    Swan,
    /// Bassoon: three tiptoes, then the shove.
    Tiptoe,
    /// Contrabassoon: the U-bend hooking back.
    UBend,
    /// Bagpipes: the bag swelling and bursting.
    Bag,
    /// Soprano Sax: three hornets.
    Hornets,
    /// Alto Sax: the spotlight's afterglow.
    Afterglow,
    /// Tenor Sax: the beach ball the crowd bats on.
    BeachBall,
    /// Bari Sax: the wrecking ball.
    WreckingBall,
    /// Bass Sax: the pad bumpers going up.
    Pads,
    /// Soprillo Sax: the live wire running rings.
    LiveWire,
    /// Sub-contrabass Sax: the 26 Hertz hum.
    Hum,
    /// Violin: the bow blade's sweep.
    BowBlade,
    /// Viola: the bow after counting rests.
    Rests,
    /// Cello: the embrace and the throw.
    Embrace,
    /// Contrabass: the walking bass.
    Walking,
    /// Octobass: the lever punch.
    Lever,
    /// Harp: the strings' glissando.
    Strings,
    /// Ukulele: the surf wave that wets.
    Surf,
    /// Acoustic: the six-string rake.
    Rake,
    /// Electric: the lightning riff.
    Lightning,
    /// Bass Guitar: the pick tossed on the diagonal.
    Pick,
    /// Drums: the drumhead rings rippling out.
    Drumheads,
    /// Snare Drum: the paradiddle's two sticks.
    Paradiddle,
    /// Bass Drum: the steamroller.
    Steamroller,
    /// Timpani: the two kettle mallets.
    Kettles,
    /// Marimba: the mallet run.
    Mallets,
    /// Piano: the keys going up.
    Keys,
    /// Organ: the pipe up through the floor.
    Pipes,
    /// Accordion: the bellows sucking in.
    Bellows,
    /// Synth: the patch cables.
    Cables,
    /// Turntables: the record turning.
    Record,
}

impl Motif {
    /// The shape this motif is drawn on.
    pub fn shape(self) -> Shape {
        use Motif::*;
        match self {
            Blasts | Hammer | Echo | Cobra | Piercing | Endpin | Tiptoe | WreckingBall | Rests | Walking | Lever
            | Pick | Paradiddle | Steamroller => Shape::Shove,
            Bell | Bag | Hum => Shape::Stomp,
            Flame | Lance | Foghorn | Rake => Shape::Pierce,
            Shell | BeachBall | Drumheads | Pipes => Shape::Lob,
            Wings | Triad | Hornets | BowBlade => Shape::Fan,
            TuningA | Lightning | Cables => Shape::Chain,
            Serpent | UBend | Bellows => Shape::Hook,
            Embrace => Shape::Throw,
            Twelfth | Swan => Shape::Swap,
            LiveWire | Record => Shape::Spin,
            Drill | Kettles | Mallets => Shape::Crack,
            Pads | Strings | Keys => Shape::Wall,
            Surf => Shape::Slick,
            Plunger | Afterglow => Shape::Sticky,
        }
    }
}

/// A fighter's own power look: its motif and its two colours.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// What it carries.
    pub motif: Motif,
    /// Its main colour.
    pub col: V3,
    /// Its second colour (a highlight, a stripe, a handle).
    pub hi: V3,
}

/// The power look of the fighter with this roster key, or `None` for a fighter with no Stage Dive row.
pub fn look_of(name: &str) -> Option<Look> {
    use Motif::*;
    let (motif, col, hi) = match name {
        "TRUMPET" => (Blasts, 0xffd63c, 0xfff6c0),
        "CORNET" => (Plunger, 0xe83a4a, 0xc8a070),
        "FLUGELHORN" => (Wings, 0xd8f0c0, 0xf4fff0),
        "BASS TRUMPET" => (Hammer, 0xdfe3ea, 0xf2c23c),
        "MELLOPHONE" => (Echo, 0xffb04a, 0xfff0d0),
        "HORN" => (Flame, 0xff5a14, 0xffc83a),
        "TROMBONE" => (Lance, 0xf2c23c, 0xfff2b0),
        "TUBA" => (Bell, 0xe8b030, 0xfff0b0),
        "EUPHONIUM" => (Shell, 0xf0ac20, 0xfff2c0),
        "BARITONE HORN" => (Triad, 0xff9ad0, 0xffe0f0),
        "SOUSAPHONE" => (Drill, 0xc0c8d8, 0x6a7080),
        "OPHICLEIDE" => (Serpent, 0x7ac04a, 0xdfe3ea),
        "FLUTE" => (Cobra, 0xbfe8ff, 0xffffff),
        "PICCOLO" => (Piercing, 0xe8f8ff, 0x8ae0ff),
        "CLARINET" => (Twelfth, 0x3a3a4c, 0xc8d0e0),
        "BASS CLARINET" => (Endpin, 0x9aa0b0, 0x2a2a36),
        "CONTRABASS CLARINET" => (Foghorn, 0x8aa0c0, 0xd8e4f0),
        "OBOE" => (TuningA, 0x6ae0d0, 0xe0fff8),
        "ENGLISH HORN" => (Swan, 0xf4f4ff, 0xffa040),
        "BASSOON" => (Tiptoe, 0xa86a3a, 0xf0d0a0),
        "CONTRABASSOON" => (UBend, 0x8a5a2a, 0xd8a868),
        "BAGPIPES" => (Bag, 0xc83a3a, 0x3a8a4a),
        "SOPRANO SAX" => (Hornets, 0xffd020, 0x1a1a22),
        "ALTO SAX" => (Afterglow, 0xe890ff, 0xfff0ff),
        "TENOR SAX" => (BeachBall, 0xff4a5a, 0x3ad0ff),
        "BARI SAX" => (WreckingBall, 0x6a6a7a, 0xb8b8c8),
        "BASS SAX" => (Pads, 0x7a5aa8, 0xd8c8ff),
        "SOPRILLO SAX" => (LiveWire, 0x64ffe0, 0xffffff),
        "SUB-CONTRABASS SAX" => (Hum, 0x8a4aff, 0xd0b8ff),
        "VIOLIN" => (BowBlade, 0xc08aff, 0xffffff),
        "VIOLA" => (Rests, 0xd07a4a, 0xffe0c8),
        "CELLO" => (Embrace, 0xe07848, 0xffd0b0),
        "CONTRABASS" => (Walking, 0xc88a4a, 0xfff6d0),
        "OCTOBASS" => (Lever, 0xb05a2a, 0xe8b890),
        "HARP" => (Strings, 0xe2b04a, 0xfff6d0),
        "UKULELE" => (Surf, 0x5ad8ff, 0xe8f8ff),
        "ACOUSTIC" => (Rake, 0xe8c890, 0xfff6e0),
        "ELECTRIC" => (Lightning, 0x64ff78, 0xffffff),
        "BASS GUITAR" => (Pick, 0xff4a8a, 0xffd0e0),
        "DRUMS" => (Drumheads, 0xff9a3a, 0xfff0e0),
        "SNARE DRUM" => (Paradiddle, 0xe8d8b0, 0xffffff),
        "BASS DRUM" => (Steamroller, 0xff6a3a, 0xffd8c0),
        "TIMPANI" => (Kettles, 0xc87a3a, 0xf4eee0),
        "MARIMBA" => (Mallets, 0xc8a878, 0xf4eee0),
        "PIANO" => (Keys, 0xffffff, 0x1a1a22),
        "ORGAN" => (Pipes, 0xc0c0d0, 0xf2c23c),
        "ACCORDION" => (Bellows, 0xff5a7a, 0xfff0f0),
        "SYNTH" => (Cables, 0xff3aa8, 0x3ad0ff),
        "TURNTABLES" => (Record, 0xbef53c, 0xffffff),
        _ => return None,
    };
    Some(Look {
        motif,
        col: hex(col),
        hi: hex(hi),
    })
}

/// The shape of the own move the mover of `m.turns[i]` played, if it played one: its power's, or, for a special
/// that pushes as its own move (two, three or many pushes, a guard, a freeze, YOUR OWN SIZE), the shape of the power
/// the special used ([`fired`]).
pub(super) fn own_shape(m: &Match, i: usize) -> Option<Shape> {
    let turn = m.turns.get(i)?;
    let shape = |f: usize| kit(&m.fighters.get(f)?.name).map(|k| tuned(k).shape);
    match &turn.play {
        TurnPlay::Move | TurnPlay::Nobody => shape(turn.mover?),
        TurnPlay::Special { .. } => {
            let (sp, power) = fired(m, i)?;
            let own_move = matches!(
                sp.form,
                Form::TwoPushes | Form::ThreePushes | Form::ManyPushes | Form::Guard | Form::Freeze
            ) || (sp.form == Form::Trick && sp.own == Own::MakeLight);
            own_move.then(|| shape(power)).flatten()
        }
        _ => None,
    }
}

/// A fighter a strike moved.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// The fighter.
    pub who: usize,
    /// The square it stood on as it was hit.
    pub at: Sq,
    /// The way it went, if it moved a square.
    pub dir: Option<Dir>,
    /// Whether its own side hit it.
    pub friendly: bool,
    /// Squares it went.
    pub len: usize,
    /// The squares it stood on, from the one it left to its last one on the stage.
    pub path: Vec<Sq>,
    /// Whether it went off the stage (over an edge or into a hole).
    pub out: bool,
    /// Whether the LED wall stopped it.
    pub wall: bool,
    /// How long its slide takes, seconds.
    pub slide: f64,
    /// How long after the strike this blow lands, seconds: one the same strike has already brought somewhere (a swap, a
    /// spin's turn) is pushed on once it is there.
    pub after: f64,
}

/// One strike of a power or a special, read back from what it did.
#[derive(Clone, Debug, PartialEq)]
pub struct Strike {
    /// When it was struck.
    pub t: f64,
    /// Where the mover stood.
    pub from: Sq,
    /// When the mover came onto `from` (its last step's landing), or last struck someone this strikes again: nothing of
    /// the strike shows before it.
    pub ready: f64,
    /// The play's next strike, if any: when it is struck and when the mover is ready for it. Once that one winds up, no
    /// solid thing of this one is drawn ([`Strike::next_winds_up`]).
    pub next: Option<(f64, f64)>,
    /// When its own tool may come: as [`Strike::ready`], but no sooner than the play's strike before it has had its
    /// moment.
    pub clear: f64,
    /// The fighters it moved (the mover's own moves left out).
    pub hits: Vec<Hit>,
    /// The mover's own move in it (a roll, walking on, a bounce back), its squares.
    pub mover_path: Vec<Sq>,
    /// Squares it cracked.
    pub cracked: Vec<Sq>,
    /// Squares it wet.
    pub wet: Vec<Sq>,
    /// Squares it walled.
    pub walls: Vec<Sq>,
    /// A sticky it stuck: on whom, which way.
    pub stuck: Option<(usize, Dir)>,
    /// The fighter it traded places with.
    pub swap: Option<usize>,
    /// The fighter it threw.
    pub thrown: Option<usize>,
    /// The squares the mover leapt along.
    pub leapt: Vec<Sq>,
    /// Fighters put back: who, from, to.
    pub rewound: Vec<(usize, Sq, Sq)>,
    /// Fighters braced or guarded.
    pub guarded: Vec<usize>,
    /// Fighters rooted, weakened or made light.
    pub marked_fighters: Vec<usize>,
    /// A push at nobody.
    pub nobody: bool,
}

impl Default for Strike {
    fn default() -> Strike {
        Strike {
            t: 0.0,
            from: Sq::new(0, 0),
            ready: f64::NEG_INFINITY,
            next: None,
            clear: f64::NEG_INFINITY,
            hits: Vec::new(),
            mover_path: Vec::new(),
            cracked: Vec::new(),
            wet: Vec::new(),
            walls: Vec::new(),
            stuck: None,
            swap: None,
            thrown: None,
            leapt: Vec::new(),
            rewound: Vec::new(),
            guarded: Vec::new(),
            marked_fighters: Vec::new(),
            nobody: false,
        }
    }
}

impl Strike {
    /// How long after the strike `t` is (before it: below 0), as a drawing whose lead-in starts `lead` seconds before
    /// the strike sees it: when the mover was ready for it later than that ([`Strike::ready`]), the lead-in is pressed
    /// into the time it had, so nothing leaves the square before the mover is on it.
    pub fn age(&self, t: f64, lead: f64) -> f64 {
        self.age_from(t, lead, self.ready)
    }

    /// [`Strike::age`] for its power's own tool, which waits for the one before it to go.
    pub fn tool_age(&self, t: f64, lead: f64) -> f64 {
        self.age_from(t, lead, self.clear)
    }

    fn age_from(&self, t: f64, lead: f64, ready: f64) -> f64 {
        // (the hit stop holds the picture on the strike itself)
        let age = if (t - self.t).abs() < 1e-6 { 0.0 } else { t - self.t };
        let room = self.t - ready;
        if age >= 0.0 || room >= lead {
            age
        } else if room <= 0.0 {
            f64::NEG_INFINITY
        } else {
            age * lead / room
        }
    }

    /// When the play's next strike starts winding up, with a lead-in of `lead` seconds: never
    /// (infinite) for the last.
    pub fn next_winds_up(&self, lead: f64) -> f64 {
        self.next.map_or(f64::INFINITY, |(t, ready)| (t - lead).max(ready))
    }

    /// Whether it did anything to draw beyond bracing or marking.
    fn acts(&self) -> bool {
        !(self.hits.is_empty()
            && self.mover_path.is_empty()
            && self.cracked.is_empty()
            && self.wet.is_empty()
            && self.walls.is_empty()
            && self.stuck.is_none()
            && self.swap.is_none()
            && self.thrown.is_none()
            && self.leapt.is_empty()
            && self.rewound.is_empty()
            && !self.nobody)
    }
}

/// A special as it fired.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    /// Its name: of the special an IDENTITY CRISIS copied, not its own (empty when it is its own push twice).
    pub name: &'static str,
    /// Its form.
    pub form: Form,
    /// Its rule of its own.
    pub own: Own,
    /// Its slot.
    pub level: Level,
    /// An IDENTITY CRISIS: the special it copied (or its own push twice), drawn with the mirror's shimmer first.
    pub copy: bool,
}

/// The special the turn `m.turns[i]` fired as it played, and the fighter whose power its own move used. IDENTITY
/// CRISIS ([`Own::CopyLast`]) plays as the engine resolves it: the other side's last special before this turn, its
/// form and rule from that fighter's kit, with that fighter's power; its own push twice, with its own power, when
/// there is none or that one was a copy too.
pub(super) fn fired(m: &Match, i: usize) -> Option<(Fired, usize)> {
    let turn = m.turns.get(i)?;
    let who = turn.mover?;
    let TurnPlay::Special { level, name, form } = &turn.play else {
        return None;
    };
    let special = |f: usize, name: &str| {
        let k = kit(&m.fighters.get(f)?.name)?;
        k.specials.iter().find(|s| s.name == name)
    };
    let (own, name) = special(who, name).map_or((Own::None, ""), |s| (s.own, s.name));
    let level = *level;
    if own != Own::CopyLast {
        return Some((
            Fired {
                name,
                form: *form,
                own,
                level,
                copy: false,
            },
            who,
        ));
    }
    let last = m.turns[..i].iter().rev().find_map(|x| match (&x.play, x.mover) {
        (TurnPlay::Special { name, .. }, Some(f)) if x.side != turn.side => Some((f, name)),
        _ => None,
    });
    let copied = last
        .and_then(|(f, name)| Some((f, special(f, name)?)))
        .filter(|(_, s)| s.own != Own::CopyLast);
    Some(match copied {
        Some((f, s)) => (
            Fired {
                name: s.name,
                form: s.form,
                own: s.own,
                level,
                copy: true,
            },
            f,
        ),
        None => (
            Fired {
                name: "",
                form: Form::TwoPushes,
                own: Own::None,
                level,
                copy: true,
            },
            who,
        ),
    })
}

/// One turn's play by its mover.
#[derive(Clone, Debug, PartialEq)]
pub struct Play {
    /// The mover.
    pub who: usize,
    /// Its power's look (`None` for a fighter without a row).
    pub look: Option<Look>,
    /// The special it fired, if any.
    pub special: Option<Fired>,
    /// When the turn starts.
    pub t_start: f64,
    /// Its one.
    pub t_one: f64,
    /// A beat.
    pub beat: f64,
    /// The squares marked for a drop.
    pub marked: Vec<Sq>,
    /// Its strikes in time order.
    pub strikes: Vec<Strike>,
    /// The way the mover faces when it pushes at nobody: toward the stage's middle.
    pub facing: Dir,
    /// How far its own power reaches, in squares (to the stage's side for a line).
    pub reach_hint: f64,
}

impl Play {
    /// When the last of it is gone: a bar after its one, or after its last push where that comes later.
    fn over(&self) -> f64 {
        let last = self.strikes.last().map_or(self.t_one, |s| s.t);
        (self.t_one + 4.0 * self.beat).max(last + 1.6)
    }
}

/// A sticky popping: when, on whom (where it stood, the way it goes), and whose sticky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Pop {
    /// When it pops.
    pub t: f64,
    /// Where its fighter stood.
    pub at: Sq,
    /// The way it sends it.
    pub dir: Option<Dir>,
    /// The sticky's owner's look.
    pub look: Option<Look>,
}

/// What the drawing of a strike needs from the picture.
pub struct Scene<'s> {
    /// The stage.
    pub geo: &'s Geo,
    /// The fighters' moves.
    pub fighters: &'s Fighters,
    /// Each fighter's colour.
    pub colors: &'s [V3],
    /// Each fighter's ring colour.
    pub rings: &'s [V3],
}

impl Scene<'_> {
    /// Where a fighter's ball sits on square `s`.
    pub fn at(&self, s: Sq) -> (f64, f64) {
        self.geo.ball_at(f64::from(s.c), f64::from(s.r))
    }

    /// The screen angle of a direction on the floor.
    pub fn ang(&self, d: Dir) -> f64 {
        dmath::atan2(f64::from(d.dr) * self.geo.ch, f64::from(d.dc) * self.geo.cw)
    }

    /// The point `n` squares from `s` along `d` (fractions allowed).
    pub fn ahead(&self, s: Sq, d: Dir, n: f64) -> (f64, f64) {
        self.geo.ball_at(
            f64::from(s.c) + f64::from(d.dc) * n,
            f64::from(s.r) + f64::from(d.dr) * n,
        )
    }

    /// Fighter `f`'s colour.
    pub fn color(&self, f: usize) -> V3 {
        self.colors.get(f).copied().unwrap_or([200.0; 3])
    }

    /// Fighter `f`'s ring colour: what a ring drawn round it (a stomp's, a guard's, a sticky's) is drawn in (stills
    /// #18), so a ring never says a fighter is on another side.
    pub fn ring(&self, f: usize) -> V3 {
        self.rings.get(f).copied().unwrap_or([200.0; 3])
    }

    /// Where fighter `f`'s ball is at `t`, else `fallback`.
    pub fn ball(&self, f: usize, t: f64, fallback: (f64, f64)) -> (f64, f64) {
        self.fighters.ball(f, t).map_or(fallback, |b| b.0)
    }

    /// The fighter standing on square `q` at `t`, if any: the one whose ball is nearest the square's spot, within a
    /// third of a square of it.
    pub fn on(&self, q: Sq, t: f64) -> Option<usize> {
        let spot = self.at(q);
        (0..self.colors.len().max(self.rings.len()))
            .filter_map(|f| {
                self.fighters
                    .ball(f, t)
                    .map(|b| (f, dmath::hypot(b.0.0 - spot.0, b.0.1 - spot.1)))
            })
            .filter(|&(_, d)| d < self.geo.cw / 3.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(f, _)| f)
    }
}

/// Every play's strikes over the whole match, worked out once.
#[derive(Clone, Debug, PartialEq)]
pub struct Powers {
    geo: Geo,
    plays: Vec<Play>,
    pops: Vec<Pop>,
}

/// The direction a fighter went along `path`, if it moved a square.
fn path_dir(path: &[Sq]) -> Option<Dir> {
    match path {
        [a, b, ..] => Dir::of(*a, *b),
        _ => None,
    }
}

/// How long the tool of a strike is seen after it lands, at least, before the play's next strike winds up, seconds.
const HOLD: f64 = 0.12;

/// The way toward the middle of a stage of side `n` from `s` (east from the middle itself).
fn to_middle(s: Sq, n: u8) -> Dir {
    let mid = Sq::new((n / 2) as i8, (n / 2) as i8);
    Dir::of(s, mid).unwrap_or(Dir::E)
}

impl Powers {
    /// The strikes in the recorded match `m` on the stage `geo`.
    pub fn new(m: &Match, geo: &Geo) -> Powers {
        let (places, fighters) = (Places::new(m), Fighters::new(m, geo));
        let beat = m.clock.beat();
        let mut plays = Vec::new();
        let mut pops = Vec::new();
        // the stickies stuck so far: on whom, whose
        let mut stuck: Vec<(usize, usize)> = Vec::new();
        for (i, turn) in m.turns.iter().enumerate() {
            for e in &turn.pops {
                if let What::Moved(mv) = &e.what
                    && let Some(&(_, owner)) = stuck.iter().rev().find(|s| s.0 == mv.who)
                    && let Some(f) = m.fighters.get(owner)
                    && let Some(&at) = mv.path.first()
                {
                    pops.push(Pop {
                        t: e.t_strike,
                        at,
                        dir: path_dir(&mv.path),
                        look: look_of(&f.name),
                    });
                }
            }
            let Some(who) = turn.mover else { continue };
            let (special, power) = match &turn.play {
                TurnPlay::Move | TurnPlay::Nobody => (None, who),
                TurnPlay::Special { .. } => match fired(m, i) {
                    Some((sp, f)) => (Some(sp), f),
                    None => continue,
                },
                _ => continue,
            };
            let play = Self::play(m, turn, (who, power), special, (&places, &fighters), beat);
            for s in &play.strikes {
                if let Some((on, _)) = s.stuck {
                    stuck.push((on, who));
                }
            }
            plays.push(play);
        }
        Powers { geo: *geo, plays, pops }
    }

    /// One turn's play by `who` with the power of `power` (itself, or the fighter an IDENTITY CRISIS copied), its
    /// events grouped into strikes by when they were struck, as the fighters play it.
    fn play(
        m: &Match,
        turn: &Turn,
        (who, power): (usize, usize),
        special: Option<Fired>,
        (places, fighters): (&Places, &Fighters),
        beat: f64,
    ) -> Play {
        let side = m.fighters[who].side;
        let mut marked = Vec::new();
        let mut strikes: Vec<Strike> = Vec::new();
        // when each event is struck, and when whoever it moves sets off
        let times: Vec<(f64, f64)> = (turn.events.iter())
            .map(|e| {
                let off = fighters.sets_off(turn, e);
                (struck_at(turn, e, beat).min(off), off)
            })
            .collect();
        let go = |e: &TimedEvent| (e.t, on_record(turn, e));
        for (e, &(own, off)) in turn.events.iter().zip(&times) {
            if let What::Marked(sqs) = &e.what {
                marked.extend(sqs.iter().copied());
                continue;
            }
            // (all of one go is one strike: whoever is not where it sets off from yet is struck after it)
            let struck = (turn.events.iter().zip(&times))
                .filter(|(o, _)| go(o) == go(e))
                .fold(own, |t, (_, o)| t.min(o.0));
            let i = match strikes.iter().position(|s| s.t == struck) {
                Some(i) => i,
                None => {
                    let before = struck - 1e-6;
                    let from = places.at(who, before).unwrap_or(m.fighters[who].start);
                    strikes.push(Strike {
                        t: struck,
                        from,
                        ready: places.arrived(who, before).unwrap_or(f64::NEG_INFINITY),
                        ..Strike::default()
                    });
                    strikes.len() - 1
                }
            };
            let s = &mut strikes[i];
            let after = off - struck;
            let hit = |mv: &Moved| Hit {
                who: mv.who,
                at: mv.path.first().copied().unwrap_or(s.from),
                dir: path_dir(&mv.path),
                friendly: m.fighters.get(mv.who).is_some_and(|f| f.side == side),
                len: mv.path.len().saturating_sub(1) + usize::from(matches!(mv.end, MoveEnd::Out { .. })),
                path: mv.path.clone(),
                out: matches!(mv.end, MoveEnd::Out { .. }),
                wall: mv.end == MoveEnd::Wall,
                slide: slide_s(mv.path.len(), beat),
                after,
            };
            match &e.what {
                What::Moved(mv) if mv.who == who => s.mover_path = mv.path.clone(),
                What::Moved(mv) => {
                    let h = hit(mv);
                    s.hits.push(h);
                }
                What::Thrown(mv) => {
                    let h = hit(mv);
                    s.thrown = Some(mv.who);
                    s.hits.push(h);
                }
                What::Swapped { b, .. } => s.swap = Some(*b),
                What::WallUp(q) => s.walls.extend(q),
                What::Cracked(q) => s.cracked.extend(q),
                What::Wet(q) => s.wet.extend(q),
                What::Stuck { on, dir } => s.stuck = Some((*on, *dir)),
                What::Guarded(w) => s.guarded.extend(w),
                What::Rooted(w) | What::Weakened(w) | What::MadeLight(w) => s.marked_fighters.extend(w),
                What::Leapt(mv) => s.leapt = mv.path.clone(),
                What::Rewound(back) => s.rewound.extend(
                    back.iter()
                        .filter_map(|mv| Some((mv.who, *mv.path.first()?, *mv.path.last()?))),
                ),
                What::Nobody => s.nobody = true,
                What::Marked(_) => {}
            }
        }
        strikes.sort_by(|a, b| a.t.total_cmp(&b.t));
        // a strike that only braces or marks joins the first one that acts
        if strikes.iter().any(Strike::acts) {
            let (mut guarded, mut marks) = (Vec::new(), Vec::new());
            for s in strikes.iter_mut().filter(|s| !s.acts()) {
                guarded.append(&mut s.guarded);
                marks.append(&mut s.marked_fighters);
            }
            let keep_t: Vec<f64> = strikes.iter().filter(|s| s.acts()).map(|s| s.t).collect();
            strikes.retain(|s| keep_t.contains(&s.t));
            strikes[0].guarded.extend(guarded);
            strikes[0].marked_fighters.extend(marks);
        }
        // a second blow on the same fighter sets out once the first has landed, not past it on its way
        for i in 1..strikes.len() {
            let (before, rest) = strikes.split_at_mut(i);
            let again = |o: &&Strike| o.hits.iter().any(|a| rest[0].hits.iter().any(|b| a.who == b.who));
            if let Some(last) = before.iter().rev().find(again).map(|o| o.t) {
                rest[0].ready = rest[0].ready.max(last);
            }
        }
        // each strike has its moment before the next one winds up over it
        for i in 1..strikes.len() {
            let (t, before) = (strikes[i].t, strikes[i - 1].t);
            strikes[i].clear = before + HOLD.min(0.4 * (t - before));
        }
        for i in 0..strikes.len() {
            strikes[i].clear = strikes[i].clear.max(strikes[i].ready);
            if i > 0 {
                strikes[i - 1].next = Some((strikes[i].t, strikes[i].clear));
            }
        }
        let from = places.at(who, turn.t_one - 1e-6).unwrap_or(m.fighters[who].start);
        if strikes.is_empty() {
            strikes.push(Strike {
                t: turn.t_one,
                from,
                ready: places.arrived(who, turn.t_one - 1e-6).unwrap_or(f64::NEG_INFINITY),
                nobody: true,
                ..Strike::default()
            });
        }
        Play {
            who,
            look: look_of(&m.fighters[power].name),
            special,
            t_start: turn.t_start,
            t_one: turn.t_one,
            beat,
            marked,
            strikes,
            facing: to_middle(from, m.stage),
            reach_hint: kit(&m.fighters[power].name)
                .map(tuned)
                .map_or(3.0, |pw| f64::from(pw.reach.min(m.stage))),
        }
    }

    /// The plays, in turn order.
    pub fn plays(&self) -> &[Play] {
        &self.plays
    }

    /// What the show does at `t` for the special that fires then, if any.
    pub(super) fn cue(&self, t: f64) -> Option<Cue> {
        (self.plays.iter())
            .filter(|p| p.special.is_some() && t >= p.t_start - 1.0 && t <= p.t_one + 6.0 * p.beat)
            .filter_map(|p| Cue::new(p.who, &p.strikes.iter().map(|s| s.t).collect::<Vec<_>>(), t))
            .max_by(|a, b| a.k.total_cmp(&b.k))
    }

    /// Draws the strikes and pops at `t` round the fighters in `fighters`: what lies on the boards on the stage's
    /// `sheet`; the rest is handed back. `colors` and `rings` by fighter.
    pub fn draw(&self, sheet: &mut Sheet, t: f64, fighters: &Fighters, colors: &[V3], rings: &[V3]) -> Struck {
        let scene = Scene {
            geo: &self.geo,
            fighters,
            colors,
            rings,
        };
        let clear = (0..colors.len().max(rings.len()))
            .filter_map(|f| fighters.ball(f, t))
            .collect();
        let mut fx = Fx::new(sheet, &self.geo, clear);
        for p in &self.plays {
            if t < p.t_start || t > p.over() {
                continue;
            }
            for s in &p.strikes {
                push::draw(&mut fx, &scene, p, s, t);
            }
            match p.special {
                Some(sp) => specials::draw(&mut fx, &scene, p, sp, t),
                None => {
                    for s in &p.strikes {
                        draw_strike(&mut fx, &scene, p, s, t);
                    }
                }
            }
        }
        for pop in &self.pops {
            draw_pop(&mut fx, &scene, pop, t);
        }
        fx.done()
    }
}

/// Who an event moves over the boards; of a swap, the one the mover trades places with.
fn moves(what: &What) -> Option<usize> {
    match what {
        What::Swapped { b, .. } => Some(*b),
        What::Moved(mv) | What::Thrown(mv) => Some(mv.who),
        _ => None,
    }
}

/// How long what an event does to whom it moves takes ([`Fighters`] plays it so).
fn takes(what: &What, beat: f64) -> f64 {
    match what {
        What::Moved(mv) if mv.path.len() > 1 => slide_s(mv.path.len(), beat),
        What::Swapped { .. } | What::Thrown(_) => beat / 2.0,
        _ => 0.0,
    }
}

/// When event `e` of `turn` is struck by the record. What puts someone out is struck a beat before it lands; what brings
/// it to the square it goes off from in the same go (a swap, a spin's turn) is struck then too, not a beat after. A leap
/// comes down as the first of those it lands on is struck.
fn on_record(turn: &Turn, e: &TimedEvent) -> f64 {
    if matches!(e.what, What::Leapt(_)) {
        return (turn.events.iter())
            .filter(|o| o.t == e.t && moves(&o.what).is_some())
            .fold(e.t_strike, |t, o| t.min(o.t_strike));
    }
    let who = moves(&e.what);
    (turn.events.iter())
        .filter(|o| who.is_some() && o.t == e.t && moves(&o.what) == who)
        .fold(e.t_strike, |t, o| t.min(o.t_strike))
}

/// When event `e` of `turn` is struck: as the record has it, but one that an earlier push of the turn is still moving
/// no sooner than that has brought it to its square.
pub(super) fn struck_at(turn: &Turn, e: &TimedEvent, beat: f64) -> f64 {
    let who = moves(&e.what);
    let before = (turn.events.iter().rev()).find(|o| who.is_some() && o.t < e.t && moves(&o.what) == who);
    let there = before.map_or(f64::NEG_INFINITY, |o| {
        (sets_off(turn, o, beat) + takes(&o.what, beat)).min(e.t)
    });
    on_record(turn, e).max(there)
}

/// When whoever event `e` of `turn` moves sets off: as it is struck, or, moved twice in one go, once the first move has
/// brought it to where the second starts.
pub(super) fn sets_off(turn: &Turn, e: &TimedEvent, beat: f64) -> f64 {
    let who = moves(&e.what);
    let before = (turn.events.iter())
        .take_while(|o| !std::ptr::eq(*o, e))
        .filter(|o| who.is_some() && o.t == e.t && moves(&o.what) == who);
    struck_at(turn, e, beat) + before.map(|o| takes(&o.what, beat)).sum::<f64>()
}

/// How long a slide along a path of `n` squares takes ([`Fighters`] plays it so).
pub(super) fn slide_s(n: usize, beat: f64) -> f64 {
    (n.saturating_sub(1) as f64 * beat / 4.0).clamp(beat / 4.0, beat / 2.0)
}

/// The squares after `from` up to `to` when `to` is straight away from it, else `to` alone.
pub(super) fn reached(from: Sq, to: Sq) -> Vec<Sq> {
    let n = (to.c - from.c).abs().max((to.r - from.r).abs());
    match Dir::of(from, to) {
        Some(d) if to.c - from.c == d.dc * n && to.r - from.r == d.dr * n => {
            (1..=n).map(|k| Sq::new(from.c + d.dc * k, from.r + d.dr * k)).collect()
        }
        _ => vec![to],
    }
}

/// The way a strike went: its first hit's way, else from the mover toward that hit; one that finds nobody goes the way of
/// the play's last strike before it that did, else the play's facing.
pub(super) fn main_dir(p: &Play, s: &Strike) -> Dir {
    let way = |s: &Strike| s.hits.first().and_then(|h| h.dir.or(Dir::of(s.from, h.at)));
    way(s)
        .or_else(|| p.strikes.iter().rev().filter(|o| o.t < s.t).find_map(way))
        .unwrap_or(p.facing)
}

/// The square at the middle of a strike that pushes everyone outward from it: one within `within` of the mover's
/// square (not that square itself), within `r` of every hit and from which every hit went straight away, nearest the
/// hits' middle; `None` when there is none.
pub(super) fn centre_of(s: &Strike, r: i8, within: i8, geo: &Geo) -> Option<Sq> {
    if s.hits.is_empty() {
        return None;
    }
    let (mc, mr) = s
        .hits
        .iter()
        .fold((0.0, 0.0), |a, h| (a.0 + f64::from(h.at.c), a.1 + f64::from(h.at.r)));
    let (mc, mr) = (mc / s.hits.len() as f64, mr / s.hits.len() as f64);
    let cheb = |a: Sq, b: Sq| (a.c - b.c).abs().max((a.r - b.r).abs());
    let mut best: Option<(f64, Sq)> = None;
    for c in 0..geo.cols as i8 {
        for rr in 0..geo.rows as i8 {
            let q = Sq::new(c, rr);
            if q == s.from || cheb(q, s.from) > within {
                continue;
            }
            let fits = s
                .hits
                .iter()
                .all(|h| cheb(q, h.at) <= r && h.dir.is_none_or(|d| Dir::of(q, h.at) == Some(d)));
            if !fits {
                continue;
            }
            let (dc, dr) = (f64::from(c) - mc, f64::from(rr) - mr);
            let far = dc * dc + dr * dr;
            if best.is_none_or(|b| far < b.0) {
                best = Some((far, q));
            }
        }
    }
    best.map(|b| b.1)
}

/// The middle of a fan's three lines: a hit going straight, else between two diagonal hits, else the one diagonal
/// hit's straight part, else the facing.
pub(super) fn fan_main(p: &Play, s: &Strike) -> Dir {
    let dirs: Vec<Dir> = s.hits.iter().filter_map(|h| h.dir).collect();
    if let Some(&d) = dirs.iter().find(|d| d.dc == 0 || d.dr == 0) {
        return d;
    }
    match dirs.as_slice() {
        [a, b, ..] if a.cw().cw() == *b || b.cw().cw() == *a => {
            if a.cw() == b.ccw() {
                a.cw()
            } else {
                a.ccw()
            }
        }
        [a, ..] => Dir { dc: 0, dr: a.dr },
        [] => p.facing,
    }
}

/// The squares a chain jumps through, nearest the mover first: the touching row from the mover to each fighter it
/// sent (the record keeps only the last one, which flies).
pub(super) fn links(s: &Strike) -> Vec<Sq> {
    let cheb = |a: Sq| (a.c - s.from.c).abs().max((a.r - s.from.r).abs());
    let mut at: Vec<Sq> = Vec::new();
    for h in &s.hits {
        at.extend(reached(s.from, h.at));
    }
    at.sort_by_key(|&q| (cheb(q), q.c, q.r));
    at.dedup();
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::fx::{dist, lerp};
    use crate::dive::shapes::{GOING, lead};
    use crate::dive::tests::{cracking, every_kit, flat_powers, lit, matches};
    use bf_stagedive::kit::KITS;

    #[test]
    fn every_kit_has_its_own_look() {
        let mut motifs = Vec::new();
        for k in KITS.iter() {
            let look = look_of(k.fighter).unwrap_or_else(|| panic!("{}: a look", k.fighter));
            assert_eq!(
                look.motif.shape(),
                tuned(k).shape,
                "{}: drawn on its own shape",
                k.fighter
            );
            motifs.push(look.motif);
        }
        motifs.sort();
        motifs.dedup();
        assert_eq!(motifs.len(), KITS.len(), "one motif a fighter");
        assert_eq!(look_of("TARGET DUMMY"), None);
    }

    /// What a strike shows at `t`: pixels on the boards, shapes in the air, lights.
    fn shown(m: &Match, pw: &Powers, fs: &Fighters, t: f64) -> [usize; 3] {
        let cols = vec![[200.0; 3]; m.fighters.len()];
        let (img, struck) = flat_powers(m, (pw, fs), t, &cols, &cols);
        [lit(&img), struck.air.len(), struck.lights.len()]
    }

    #[test]
    fn each_power_shows_as_it_strikes() {
        for (k, m) in KITS.iter().zip(every_kit()) {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            let play = pw
                .plays()
                .iter()
                .find(|p| p.special.is_none() && m.fighters[p.who].side == 0 && !p.strikes[0].nobody)
                .unwrap_or_else(|| panic!("{}: an own move", k.fighter));
            assert_eq!(play.look.map(|l| l.motif.shape()), Some(tuned(k).shape));
            for s in &play.strikes {
                let most = [-0.2, -0.1, 0.0, 0.05, 0.15]
                    .map(|dt| shown(m, &pw, &fs, s.t + dt))
                    .into_iter()
                    .fold([0; 3], |a, b| std::array::from_fn(|i| a[i].max(b[i])));
                assert!(
                    most[0] > 30 && most[1] > 0 && most[2] > 0,
                    "{}: its strike at {:.2} shows on the boards, in the air and as light: {most:?}",
                    k.fighter,
                    s.t
                );
            }
        }
    }

    /// Two strikes of one play never have their tools out at once: the first one's shrinks away as the second winds up, and
    /// each has its moment after it lands (review R3, I1).
    #[test]
    fn one_tool_at_a_time() {
        let (mut pairs, mut both_seen, mut shrinking) = (0, 0, 0);
        for m in every_kit().iter().chain(matches()).chain([cracking()]) {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            let cols = vec![[200.0; 3]; m.fighters.len()];
            let scene = Scene {
                geo: &geo,
                fighters: &fs,
                colors: &cols,
                rings: &cols,
            };
            let mut sheet = Sheet::black(&geo);
            // the tools of one strike at a time (a splinter or a drop of water is no tool: it has few parts)
            let mut tools = |p: &Play, s: &Strike, t: f64| {
                let mut fx = Fx::new(&mut sheet, &geo, Vec::new());
                draw_strike(&mut fx, &scene, p, s, t);
                let tool = |a: &&crate::dive::air::Air| match &a.what {
                    crate::dive::air::What::Body(parts) => parts.len() > 3,
                    crate::dive::air::What::Pipe(..) => true,
                    _ => false,
                };
                fx.out.air.iter().filter(tool).count()
            };
            for p in pw.plays() {
                for w in p.strikes.windows(2) {
                    pairs += 1;
                    let mut seen = [false; 2];
                    // (from when on the first one's shrinks, and by when it is gone)
                    let next = p.look.map_or(w[1].t, |l| w[0].next_winds_up(lead(l.motif)));
                    for i in 0..40 {
                        let t = lerp(w[0].t - 0.2, w[1].t + 0.2, f64::from(i) / 39.0);
                        let now = [tools(p, &w[0], t), tools(p, &w[1], t)];
                        assert!(
                            now[0] == 0 || now[1] == 0 || t < next + GOING,
                            "{:?} at {t:.2}: {now:?} tools",
                            p.look
                        );
                        shrinking += usize::from(now[0] > 0 && (next + 0.02..next + 0.08).contains(&t));
                        seen = [seen[0] || now[0] > 0, seen[1] || now[1] > 0];
                    }
                    both_seen += usize::from(seen == [true; 2]);
                }
            }
        }
        assert!(pairs > 20 && both_seen > 5, "{both_seen} of {pairs} pairs show both");
        assert!(shrinking > 5, "{shrinking} tools seen on their way out");
    }

    /// Strike `k` of the play `p` alone, its special's gather included, drawn at `t`: how much of it shows.
    fn alone(m: &Match, fs: &Fighters, p: &Play, k: usize, t: f64) -> usize {
        let mut q = p.clone();
        q.strikes = vec![p.strikes[k].clone()];
        let pw = Powers {
            geo: Geo::new(m.stage),
            plays: vec![q],
            pops: Vec::new(),
        };
        shown(m, &pw, fs, t).iter().sum()
    }

    /// Over every strike of the fixtures, nothing of it shows before the mover came onto the square it strikes from:
    /// a lead-in longer than the time the mover had is pressed into that time.
    #[test]
    fn nothing_leaves_a_square_before_the_mover_is_on_it() {
        let (mut checked, mut pressed) = (0, 0);
        for (i, m) in matches().iter().chain([cracking()]).chain(every_kit()).enumerate() {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            for p in pw.plays() {
                for (k, s) in p.strikes.iter().enumerate() {
                    if s.t - s.ready < 0.9 {
                        pressed += 1;
                    }
                    // (every strike just before; one in three further back too, where a longer wind-up would show)
                    let further = if k % 3 == 0 { &[0.001, 0.2][..] } else { &[0.001] };
                    for before in further {
                        let t = s.ready - before;
                        if t < p.t_start || t >= s.t {
                            continue;
                        }
                        checked += 1;
                        let shown = alone(m, &fs, p, k, t);
                        assert_eq!(
                            shown, 0,
                            "match {i}: fighter {}'s strike at {:.3} shows at {t:.3}, before it came onto {:?} at {:.3}",
                            p.who, s.t, s.from, s.ready
                        );
                    }
                }
            }
        }
        assert!(checked > 300 && pressed > 100, "{checked} checked, {pressed} pressed");
    }

    /// Every blow of the fixtures lands where the ball it strikes is as it lands, and the ball goes on from there without
    /// a jump: one moved twice in one go (a swap, a spin's turn) and one that quick pushes drive over the edge too.
    #[test]
    fn a_blow_lands_on_the_ball_it_strikes() {
        let (mut seen, mut later) = (0, 0);
        for m in matches().iter().chain(every_kit()) {
            let geo = Geo::new(m.stage);
            let (pw, fs) = (Powers::new(m, &geo), Fighters::new(m, &geo));
            for (p, s) in pw.plays().iter().flat_map(|p| p.strikes.iter().map(move |s| (p, s))) {
                for h in s.hits.iter().filter(|h| Some(h.who) != s.thrown) {
                    let what = format!(
                        "{}'s blow at {:.3} + {:.3} on {}",
                        m.fighters[p.who].name, s.t, h.after, h.who
                    );
                    let from = geo.tc(f64::from(h.at.c), f64::from(h.at.r));
                    let on = |(x, y): (f64, f64)| (geo.x0..=geo.x1()).contains(&x) && y <= geo.front();
                    let mut was = from;
                    for i in 0..48 {
                        let t = s.t + h.after + 1e-6 + f64::from(i) / 240.0;
                        // (its dive over the edge is not the blow's any more)
                        let Some((now, _)) = fs.ball(h.who, t).filter(|b| on(b.0)) else {
                            break;
                        };
                        let far = dist(was, now);
                        assert!(far < if i == 0 { 2.0 } else { 60.0 }, "{what}: {far:.0} off after {i}");
                        was = now;
                    }
                    seen += 1;
                    later += usize::from(h.after > 0.0);
                }
            }
        }
        assert!(
            seen > 300 && later > 8,
            "{seen} blows, {later} of them after a move of the same strike"
        );
    }

    #[test]
    fn strikes_read_back_the_record() {
        for m in matches() {
            let pw = Powers::new(m, &Geo::new(m.stage));
            let movers = m
                .turns
                .iter()
                .filter(|t| matches!(t.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody))
                .count();
            assert_eq!(pw.plays().len(), movers, "a play for every turn with a mover");
            for p in pw.plays() {
                assert!(!p.strikes.is_empty());
                assert!(p.strikes.windows(2).all(|w| w[0].t < w[1].t), "strikes in time order");
                for s in &p.strikes {
                    assert!(s.hits.iter().all(|h| h.who != p.who), "the mover never hits itself");
                }
            }
        }
    }

    #[test]
    fn a_lob_finds_where_it_landed() {
        let hit = |c, r, d: Dir| Hit {
            who: 1,
            at: Sq::new(c, r),
            dir: Some(d),
            friendly: false,
            len: 1,
            path: Vec::new(),
            out: false,
            wall: false,
            slide: 0.0,
            after: 0.0,
        };
        let s = Strike {
            from: Sq::new(0, 0),
            hits: vec![hit(2, 3, Dir::NW), hit(4, 3, Dir::NE), hit(3, 5, Dir::S)],
            ..Strike::default()
        };
        assert_eq!(centre_of(&s, 1, 5, &Geo::new(6)), Some(Sq::new(3, 4)));
        assert_eq!(centre_of(&Strike::default(), 1, 5, &Geo::new(6)), None);
    }

    #[test]
    fn a_chain_runs_through_the_touching_row() {
        let s = Strike {
            from: Sq::new(1, 1),
            hits: vec![Hit {
                who: 1,
                at: Sq::new(4, 1),
                dir: Some(Dir::E),
                friendly: false,
                len: 3,
                path: Vec::new(),
                out: false,
                wall: false,
                slide: 0.0,
                after: 0.0,
            }],
            ..Strike::default()
        };
        assert_eq!(links(&s), vec![Sq::new(2, 1), Sq::new(3, 1), Sq::new(4, 1)]);
    }

    #[test]
    fn a_fan_finds_its_middle_line() {
        let p = Play {
            who: 0,
            look: None,
            special: None,
            t_start: 0.0,
            t_one: 1.0,
            beat: 0.5,
            marked: Vec::new(),
            strikes: Vec::new(),
            facing: Dir::E,
            reach_hint: 3.0,
        };
        let with = |dirs: &[Dir]| Strike {
            hits: dirs
                .iter()
                .map(|&d| Hit {
                    who: 1,
                    at: Sq::new(2, 2),
                    dir: Some(d),
                    friendly: false,
                    len: 1,
                    path: Vec::new(),
                    out: false,
                    wall: false,
                    slide: 0.0,
                    after: 0.0,
                })
                .collect(),
            ..Strike::default()
        };
        assert_eq!(fan_main(&p, &with(&[Dir::S])), Dir::S);
        assert_eq!(fan_main(&p, &with(&[Dir::NE, Dir::SE])), Dir::E);
        assert_eq!(fan_main(&p, &with(&[Dir::SW, Dir::SE])), Dir::S);
        assert_eq!(fan_main(&p, &with(&[])), Dir::E);
    }

    /// CO2: a push of a teammate shows red (its light, its path, its star); a push of an enemy does not.
    #[test]
    fn friendly_fire_shows_red() {
        let m = crate::dive::fighters::tests::friendly_fire();
        let geo = Geo::new(m.stage);
        let (pw, fs) = (Powers::new(&m, &geo), Fighters::new(&m, &geo));
        let ring = vec![[30.0, 90.0, 250.0]; m.fighters.len()];
        let red = |c: V3| c[0] > 2.0 * c[2];
        let look = |t: f64| {
            let (img, struck) = flat_powers(&m, (&pw, &fs), t, &ring, &ring);
            let boards = img
                .data
                .chunks(3)
                .filter(|p| red([p[0], p[1], p[2]].map(f64::from)))
                .count();
            (boards, struck.lights.iter().any(|l| red(l.col)))
        };
        let (t1, t2) = (m.turns[0].t_one, m.turns[1].t_one);
        for t in [t1 + 0.02, t1 + 0.05] {
            assert!(look(t).0 > 100, "the friendly push at {t:.2}: {:?}", look(t));
        }
        assert!(look(t1 + 0.05).1, "and its light is red");
        // (the blow's own shapes are not looked at: TRUMPET's brass is no red)
        assert_eq!(look(t2 + 0.05), (0, false), "an enemy push does not");
    }
}
