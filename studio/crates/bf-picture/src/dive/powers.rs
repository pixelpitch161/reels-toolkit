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
use bf_dive::kit::kit;

use super::arts::{Form, Shape, art};
use super::cue::{Act, Cues, Did, Dir, Plays, Sq, Ways as _};
use super::fighters::Fighters;
use super::fx::{Fx, Struck};
use super::geo::Geo;
use super::places::Places;
use super::shapes::draw_strike;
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

/// A fighter a strike hit.
#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// The fighter.
    pub who: usize,
    /// The square it stood on as it was hit.
    pub at: Sq,
    /// The way it went, if it moved a square.
    pub dir: Option<Dir>,
    /// Squares it went.
    pub len: usize,
    /// The squares it stood on, from the one it left to its last one.
    pub path: Vec<Sq>,
    /// Whether the LED wall stopped it.
    pub wall: bool,
    /// How long its slide takes, seconds.
    pub slide: f64,
    /// How long after the strike this blow lands, seconds: a wave gets to one after the other.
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
    /// The fighters it hit.
    pub hits: Vec<Hit>,
    /// Squares it cracked.
    pub cracked: Vec<Sq>,
    /// Squares it wet.
    pub wet: Vec<Sq>,
    /// Squares it walled.
    pub walls: Vec<Sq>,
    /// What stays on a fighter: on whom, and which way it came.
    pub stuck: Option<(usize, Dir)>,
    /// The fighter it traded places with.
    pub swap: Option<usize>,
    /// The fighter it threw.
    pub thrown: Option<usize>,
    /// Fighters put back: who, from, to.
    pub rewound: Vec<(usize, Sq, Sq)>,
    /// Fighters it guards.
    pub guarded: Vec<usize>,
    /// Fighters it freezes.
    pub froze: Vec<usize>,
    /// Where it came down, if it is something that falls on a square.
    pub land: Option<Sq>,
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
            cracked: Vec::new(),
            wet: Vec::new(),
            walls: Vec::new(),
            stuck: None,
            swap: None,
            thrown: None,
            rewound: Vec::new(),
            guarded: Vec::new(),
            froze: Vec::new(),
            land: None,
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

    /// [`Strike::age`] when the mover was ready for it at `ready`.
    pub(super) fn age_from(&self, t: f64, lead: f64, ready: f64) -> f64 {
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

    /// Whether it did anything to draw beyond guarding or freezing.
    fn acts(&self) -> bool {
        !(self.hits.is_empty()
            && self.cracked.is_empty()
            && self.wet.is_empty()
            && self.walls.is_empty()
            && self.stuck.is_none()
            && self.swap.is_none()
            && self.thrown.is_none()
            && self.rewound.is_empty()
            && self.land.is_none()
            && !self.nobody)
    }
}

/// A special as it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fired {
    /// Its name: of the special an IDENTITY CRISIS plays back, not its own.
    pub name: &'static str,
    /// Its picture.
    pub form: Form,
    /// An IDENTITY CRISIS: what it plays back is drawn with the mirror's shimmer first.
    pub copy: bool,
}

/// What `act` plays as a special, if it does, and the fighter whose look it has: its own, or that of the one whose special
/// it plays back.
fn fired(cues: &Cues, act: &Act) -> (Option<Fired>, usize) {
    let Plays::Special { slot, of } = act.plays else {
        return (None, act.who);
    };
    let (power, slot) = of.unwrap_or((act.who, slot));
    let key = cues.fighters[power].name.as_str();
    let special = art(key)
        .and_then(|a| a.form(slot))
        .zip(kit(key))
        .map(|(form, k)| Fired {
            name: k.mv(slot).name,
            form,
            copy: of.is_some(),
        });
    (special, power)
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
    /// The way the mover strikes; when it finds nobody, toward the stage's middle.
    pub facing: Dir,
    /// The squares its strike runs along or shoots from ([`Act::row`]).
    pub row: Vec<Sq>,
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
        dmath::atan2(f64::from(d.dr()) * self.geo.ch, f64::from(d.dc()) * self.geo.cw)
    }

    /// The point `n` squares from `s` along `d` (fractions allowed).
    pub fn ahead(&self, s: Sq, d: Dir, n: f64) -> (f64, f64) {
        self.geo.ball_at(
            f64::from(s.c) + f64::from(d.dc()) * n,
            f64::from(s.r) + f64::from(d.dr()) * n,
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

/// The way toward the middle of the stage from `s` (east from the middle itself).
fn to_middle(s: Sq, geo: &Geo) -> Dir {
    let mid = Sq::new((geo.cols / 2) as i8, (geo.rows / 2) as i8);
    Dir::of(s, mid).unwrap_or(Dir::E)
}

impl Powers {
    /// The strikes of `cues` on the stage `geo`, with the fighters where `places` has them.
    pub fn new(cues: &Cues, geo: &Geo, places: &Places) -> Powers {
        let acts = cues.acts.iter().filter(|a| a.plays != Plays::Nothing && !a.own);
        Powers {
            geo: *geo,
            plays: acts.map(|a| Self::play(cues, a, geo, places)).collect(),
        }
    }

    /// What `act` plays, what it does put together into strikes by when each was struck.
    fn play(cues: &Cues, act: &Act, geo: &Geo, places: &Places) -> Play {
        let (who, beat) = (act.who, cues.beat());
        let (special, power) = fired(cues, act);
        // where the mover stood as something was struck, and since when
        let stood = |struck: f64| {
            if let Some(s) = act.steps.iter().rfind(|s| (s.t.1 - struck).abs() < 1e-6) {
                return (s.to, struck);
            }
            let before = struck - 1e-6;
            (
                places.at(who, before).unwrap_or(cues.fighters[who].start),
                places.arrived(who, before).unwrap_or(f64::NEG_INFINITY),
            )
        };
        let mut marked = Vec::new();
        let mut strikes: Vec<Strike> = Vec::new();
        for d in &act.does {
            if let Did::Marked(sqs) = &d.what {
                marked.extend(sqs.iter().copied());
                continue;
            }
            let i = match strikes.iter().position(|s| (s.t - d.struck).abs() < 1e-6) {
                Some(i) => i,
                None => {
                    let (from, ready) = stood(d.struck);
                    strikes.push(Strike {
                        t: d.struck,
                        from,
                        ready,
                        ..Strike::default()
                    });
                    strikes.len() - 1
                }
            };
            let s = &mut strikes[i];
            let hit = |who: usize, path: &[Sq], wall: bool| Hit {
                who,
                at: path[0],
                dir: path_dir(path),
                len: path.len() - 1,
                path: path.to_vec(),
                wall,
                slide: slide_s(path.len(), beat),
                after: d.t - d.struck,
            };
            match &d.what {
                Did::Hit { who, path, wall } => s.hits.push(hit(*who, path, *wall)),
                Did::Threw { who, path } => {
                    s.thrown = Some(*who);
                    s.hits.push(hit(*who, path, false));
                }
                Did::Swapped(b) => s.swap = Some(*b),
                Did::Raised(q) => s.walls.extend(q),
                Did::Broke(q) => s.cracked.extend(q),
                Did::Wet(q) => s.wet.extend(q),
                Did::Stuck(on) => {
                    let way = places.at(*on, d.struck - 1e-6).and_then(|at| Dir::of(s.from, at));
                    s.stuck = Some((*on, way.unwrap_or(Dir::E)));
                }
                Did::Guarded(w) => s.guarded.extend(w),
                Did::Froze(w) => s.froze.extend(w),
                Did::Rewound(back) => s.rewound.extend(back),
                Did::Landed(q) => s.land = Some(*q),
                Did::Marked(_) => {}
            }
        }
        strikes.sort_by(|a, b| a.t.total_cmp(&b.t));
        // a strike that only guards or freezes joins the first one that acts
        if strikes.iter().any(Strike::acts) {
            let (mut guarded, mut froze) = (Vec::new(), Vec::new());
            for s in strikes.iter_mut().filter(|s| !s.acts()) {
                guarded.append(&mut s.guarded);
                froze.append(&mut s.froze);
            }
            strikes.retain(Strike::acts);
            strikes[0].guarded.extend(guarded);
            strikes[0].froze.extend(froze);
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
        let (from, ready) = stood(act.t_one);
        if strikes.is_empty() {
            strikes.push(Strike {
                t: act.t_one,
                from,
                ready,
                nobody: true,
                ..Strike::default()
            });
        }
        let key = cues.fighters[power].name.as_str();
        Play {
            who,
            look: look_of(key),
            special,
            t_start: act.t_start,
            t_one: act.t_one,
            beat,
            marked,
            strikes,
            facing: act.face.unwrap_or_else(|| to_middle(from, geo)),
            row: act.row.clone(),
            reach_hint: kit(key).map_or(3.0, |k| f64::from(k.reach.min(geo.cols.max(geo.rows)))),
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

    /// Draws the strikes at `t` round the fighters in `fighters`: what lies on the boards on the stage's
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
        fx.done()
    }
}

/// How long a slide along a path of `n` squares takes ([`Fighters`] plays it so).
pub(super) fn slide_s(n: usize, beat: f64) -> f64 {
    (n.saturating_sub(1) as f64 * beat / 4.0).clamp(beat / 4.0, beat / 2.0)
}

/// The way from the mover to whom `h` hits: the nearest of the eight.
pub(super) fn way_to(s: &Strike, h: &Hit) -> Option<Dir> {
    Dir::near(f64::from(h.at.c - s.from.c), f64::from(h.at.r - s.from.r))
}

/// How far from the mover whom `h` hits stands, in squares.
pub(super) fn off(s: &Strike, h: &Hit) -> i8 {
    (h.at.c - s.from.c).abs().max((h.at.r - s.from.r).abs())
}

/// The way a strike goes: the way its mover faces when somebody it hits stands there, else toward the nearest one it hits;
/// one that finds nobody goes the way of the play's last strike before it that did, else the way the mover faces. (Never
/// the way it sends them: a pull or a bend sends them another way than it goes.)
pub(super) fn main_dir(p: &Play, s: &Strike) -> Dir {
    let way = |s: &Strike| {
        if s.hits.iter().any(|h| way_to(s, h) == Some(p.facing)) {
            return Some(p.facing);
        }
        let nearest = s.hits.iter().filter(|h| h.at != s.from).min_by_key(|h| off(s, h));
        nearest.and_then(|h| way_to(s, h))
    };
    way(s)
        .or_else(|| p.strikes.iter().rev().filter(|o| o.t < s.t).find_map(way))
        .unwrap_or(p.facing)
}

/// The middle of a fan that reaches `wide` eighths of a circle to either side: the way with the most of whom it hits
/// inside, of several the nearest to the one the mover faces.
pub(super) fn fan_main(p: &Play, s: &Strike, wide: u8) -> Dir {
    let ways: Vec<Dir> = s.hits.iter().filter_map(|h| way_to(s, h)).collect();
    let misses = |d: Dir| ways.iter().filter(|w| w.apart(d) > wide).count();
    (Dir::ALL.into_iter())
        .min_by_key(|&d| (misses(d), d.apart(p.facing)))
        .unwrap_or(p.facing)
}

/// The squares a chain jumps through after the mover's: whom it hits, one after the other.
pub(super) fn links(s: &Strike) -> Vec<Sq> {
    let mut at: Vec<Sq> = Vec::new();
    for h in &s.hits {
        if !at.contains(&h.at) {
            at.push(h.at);
        }
    }
    at
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dive::fixtures::{Staged, few, moves};
    use crate::dive::fx::{dist, lerp};
    use crate::dive::shapes::{GOING, lead};
    use crate::dive::tests::{flat_powers, lit};
    use bf_dive::kit::{KITS, Slot};

    #[test]
    fn every_kit_has_its_own_look() {
        let mut motifs = Vec::new();
        for k in KITS.iter() {
            let look = look_of(k.key).unwrap_or_else(|| panic!("{}: a look", k.key));
            let shape = art(k.key).map(|a| a.shape);
            assert_eq!(Some(look.motif.shape()), shape, "{}: drawn on its own shape", k.key);
            motifs.push(look.motif);
        }
        motifs.sort();
        motifs.dedup();
        assert_eq!(motifs.len(), KITS.len(), "one motif a fighter");
        assert_eq!(look_of("TARGET DUMMY"), None);
    }

    /// The strikes of `st`.
    fn powers(st: &Staged) -> Powers {
        Powers::new(&st.cues, &st.geo, &st.places)
    }

    /// What a strike shows at `t`: pixels on the boards, shapes in the air, lights.
    fn shown(st: &Staged, pw: &Powers, t: f64) -> [usize; 3] {
        let cols = vec![[200.0; 3]; st.m.fighters.len()];
        let (img, struck) = flat_powers(st, pw, t, &cols, &cols);
        [lit(&img), struck.air.len(), struck.lights.len()]
    }

    /// The play `p` of `st` alone.
    fn only(st: &Staged, p: Play) -> Powers {
        Powers {
            geo: st.geo,
            plays: vec![p],
        }
    }

    /// Every fighter's four moves are seen as they strike: on the boards, in the air and as light.
    #[test]
    fn each_move_shows_as_it_strikes() {
        for &(name, slot, st, sn) in moves() {
            let turn = &st.m.turns[sn as usize - 1];
            let pw = powers(st);
            let one = st.m.clock.at(turn.hit());
            let play = pw.plays().iter().find(|p| p.t_one == one).expect("its play");
            assert_eq!((play.who, play.special.is_some()), (turn.who, slot != Slot::Ability));
            let alone = only(st, play.clone());
            // (looked at until it has shown in all three: most have by their first strike)
            let times = (play.strikes.iter()).flat_map(|s| [0.05, 0.15, 0.0, -0.1, -0.2, 0.3].map(|dt| s.t + dt));
            let mut most = [0; 3];
            for t in times {
                let now = shown(st, &alone, t);
                most = std::array::from_fn(|i| most[i].max(now[i]));
                if most[0] > 30 && most[1] > 0 && most[2] > 0 {
                    break;
                }
            }
            assert!(
                most[0] > 30 && most[1] > 0 && most[2] > 0,
                "{name} {slot:?}: its strike at {one:.2} shows on the boards, in the air and as light: {most:?}"
            );
        }
    }

    /// Two strikes of one play never have their tools out at once: the first one's shrinks away as the second winds up, and
    /// each has its moment after it lands (review R3, I1).
    #[test]
    fn one_tool_at_a_time() {
        let (mut pairs, mut both_seen, mut shrinking) = (0, 0, 0);
        for st in few() {
            let (geo, pw) = (&st.geo, powers(st));
            let cols = vec![[200.0; 3]; st.m.fighters.len()];
            let scene = Scene {
                geo,
                fighters: &st.fighters,
                colors: &cols,
                rings: &cols,
            };
            let mut sheet = Sheet::black(geo);
            // the tools of one strike at a time (a splinter or a drop of water is no tool: it has few parts)
            let mut tools = |p: &Play, s: &Strike, t: f64| {
                let mut fx = Fx::new(&mut sheet, geo, Vec::new());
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
    fn alone(st: &Staged, p: &Play, k: usize, t: f64) -> usize {
        let mut q = p.clone();
        q.strikes = vec![p.strikes[k].clone()];
        shown(st, &only(st, q), t).iter().sum()
    }

    /// Over every strike of the fixtures, nothing of it shows before the mover came onto the square it strikes from:
    /// a lead-in longer than the time the mover had is pressed into that time.
    #[test]
    fn nothing_leaves_a_square_before_the_mover_is_on_it() {
        let (mut checked, mut pressed) = (0, 0);
        for (i, st) in few().enumerate() {
            for p in powers(st).plays() {
                for (k, s) in p.strikes.iter().enumerate() {
                    if s.t - s.ready < 0.9 {
                        pressed += 1;
                    }
                    // (the keyboard is one for all of its strikes)
                    if k > 0 && p.special.as_ref().is_some_and(|f| f.name == "88 KEYS") {
                        continue;
                    }
                    // (every strike just before; one in three further back too, where a longer wind-up would show)
                    let further = if k % 3 == 0 { &[0.001, 0.2][..] } else { &[0.001] };
                    for before in further {
                        let t = s.ready - before;
                        if t < p.t_start || t >= s.t {
                            continue;
                        }
                        checked += 1;
                        let shown = alone(st, p, k, t);
                        assert_eq!(
                            shown,
                            0,
                            "fight {i}: {}'s {:?} at {:.3} shows at {t:.3}, before it came onto {:?} at {:.3}",
                            st.m.fighters[p.who].name,
                            p.special.as_ref().map(|f| f.name),
                            s.t,
                            s.from,
                            s.ready
                        );
                    }
                }
            }
        }
        assert!(checked > 300 && pressed > 100, "{checked} checked, {pressed} pressed");
    }

    /// Every blow of the fixtures lands where the ball it strikes is as it lands, and the ball goes on from there without
    /// a jump: one moved twice in one go (a swap, a spin's turn) and one that quick pushes drive over the edge too. The odd
    /// one catches its ball on the way to somewhere: on the square nearest to it.
    #[test]
    fn a_blow_lands_on_the_ball_it_strikes() {
        let (mut seen, mut later, mut moving) = (0, 0, 0);
        for st in few() {
            let (m, geo, fs, pw) = (st.m, &st.geo, &st.fighters, powers(st));
            for (p, s) in pw.plays().iter().flat_map(|p| p.strikes.iter().map(move |s| (p, s))) {
                for h in s.hits.iter().filter(|h| Some(h.who) != s.thrown) {
                    let what = format!(
                        "{}'s blow at {:.3} + {:.3} on {}",
                        m.fighters[p.who].name, s.t, h.after, h.who
                    );
                    let from = geo.tc(f64::from(h.at.c), f64::from(h.at.r));
                    let on = |(x, y): (f64, f64)| (geo.x0..=geo.x1()).contains(&x) && y <= geo.front();
                    let out = st.cues.out(h.who).map_or(f64::INFINITY, |o| o.t);
                    let mut was = from;
                    for i in 0..48 {
                        let t = s.t + h.after + 1e-6 + f64::from(i) / 240.0;
                        // (its way over the edge is not the blow's any more, nor what the next one does)
                        let Some((now, _)) = fs.ball(h.who, t).filter(|b| on(b.0) && t < out) else {
                            break;
                        };
                        let far = dist(was, now);
                        assert!(far < 72.0, "{what}: {far:.0} off after {i}");
                        moving += usize::from(i == 0 && far > 2.0);
                        was = now;
                    }
                    seen += 1;
                    later += usize::from(h.after > 0.0);
                }
            }
        }
        assert!(
            seen > 300 && later > 8 && moving * 200 < seen,
            "{seen} blows, {later} of them after a move of the same strike, {moving} on a moving ball"
        );
    }

    /// Every act but a walk is a play, its strikes in time order, and its mover never hits itself.
    #[test]
    fn strikes_read_back_the_cue_sheet() {
        for st in few() {
            let pw = powers(st);
            let acts = st.cues.acts.iter().filter(|a| a.plays != Plays::Nothing).count();
            assert_eq!(pw.plays().len(), acts, "a play for every act that strikes");
            for p in pw.plays() {
                assert!(!p.strikes.is_empty());
                assert!(p.strikes.windows(2).all(|w| w[0].t < w[1].t), "strikes in time order");
                for s in &p.strikes {
                    assert!(s.hits.iter().all(|h| h.who != p.who), "the mover never hits itself");
                }
            }
        }
    }

    /// A hit on whoever stands on `at`, sent the way `dir`.
    fn hit(at: (i8, i8), dir: Dir) -> Hit {
        Hit {
            who: 1,
            at: Sq::new(at.0, at.1),
            dir: Some(dir),
            len: 1,
            path: Vec::new(),
            wall: false,
            slide: 0.0,
            after: 0.0,
        }
    }

    /// A strike from (3, 3) that hits whoever stands on `at`, all of them sent up the stage.
    fn at(at: &[(i8, i8)]) -> Strike {
        Strike {
            from: Sq::new(3, 3),
            hits: at.iter().map(|&q| hit(q, Dir::N)).collect(),
            ..Strike::default()
        }
    }

    /// A play facing to the right.
    fn facing_right() -> Play {
        Play {
            who: 0,
            look: None,
            special: None,
            t_start: 0.0,
            t_one: 1.0,
            beat: 0.5,
            marked: Vec::new(),
            strikes: Vec::new(),
            facing: Dir::E,
            row: Vec::new(),
            reach_hint: 3.0,
        }
    }

    #[test]
    fn a_chain_runs_from_one_it_hits_to_the_next() {
        let s = at(&[(4, 1), (1, 2), (5, 5), (1, 2)]);
        assert_eq!(links(&s), vec![Sq::new(4, 1), Sq::new(1, 2), Sq::new(5, 5)]);
    }

    /// A strike goes where the mover faces, or to whom it hits; never where it sends them.
    #[test]
    fn a_strike_goes_to_whom_it_hits() {
        let p = facing_right();
        assert_eq!(main_dir(&p, &at(&[])), Dir::E);
        assert_eq!(main_dir(&p, &at(&[(1, 1), (6, 3)])), Dir::E);
        assert_eq!(main_dir(&p, &at(&[(0, 3), (3, 5)])), Dir::S);
    }

    #[test]
    fn a_fan_finds_its_middle_line() {
        let p = facing_right();
        assert_eq!(
            fan_main(&p, &at(&[(3, 5)]), 1),
            Dir(1),
            "as near to its face as will do"
        );
        assert_eq!(fan_main(&p, &at(&[(3, 5)]), 0), Dir::S);
        // (up and down to the right; down to the left and to the right)
        assert_eq!(fan_main(&p, &at(&[(4, 2), (4, 4)]), 1), Dir::E);
        assert_eq!(fan_main(&p, &at(&[(2, 4), (4, 4)]), 1), Dir::S);
        assert_eq!(fan_main(&p, &at(&[]), 1), Dir::E);
    }
}
