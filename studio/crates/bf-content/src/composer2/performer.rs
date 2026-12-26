//! The performer of Composer 2: how each written note is played. It reads the instrument's idiom sheet and gives
//! every note of a part its strength, start, slur, technique, mute, bend and vibrato, from four things: where the
//! technique ramp is, where the note sits in its phrase, whether a hit lands on it, and what the instrument does.
//!
//! - Technique grows with the ramp: the sheet's light ways from FIGHT!, its middle ways from a third of the way
//!   in, its heavy ways from two thirds. A quiet colour of the light level (a mute, a subtone) goes when the middle
//!   level begins.
//! - A showy way (a growl, a shake, a fall, a scoop...) never sits on two notes in a row, and the share of tune
//!   notes that carry one is capped: none in the first third, about a sixth after it, about four in ten by the K.O.
//!   Among the ways that fit a note, the one used least so far is taken, so a fight hears all of them.
//! - A hit pushes the note it lands on; a strong hit strikes a held backing note again; a heavy hit plays the
//!   sheet's heavy-hit sound on its exact time (on the note it lands on, else on a short extra note at the pitch
//!   of the note before); the K.O. hit's is the last note of the winner's part. A heavy hit inside the fighter's
//!   own special move gets no note: the move's sound is the fighter's voice there.
//! - An instrument that plays chords sounds a backing chord as it would: strummed down on the beats and up between
//!   them, rolled, or under the hands at once. Each note of a chord sits under a single backing note's level, so
//!   the chord as a whole is as loud as one. A rolled chord under a tune note, an octave under it and tremolo
//!   picking are showy ways made of notes: the extra notes are the performer's.
//! - Strengths, accents and the shapes of bends and swells come from a small fixed set, so equal notes are built
//!   once. A note's place in the level window is its [`WrittenNote::db`], which the player applies as a gain.

use bf_core::fightfile::HITS_LEVEL;
use bf_sound::music::written::{NoteKind, WrittenNote};
use bf_sound::voice::engine2::play::{Bend, Mallet, Mute, Play, Stops, Swell, Technique, Vibrato};
use bf_sound::voice::engine2::synth_drums::{DRAG_LEAD, FLAM_LEAD};

use super::fight_map::{FightMap, Grade};
use super::guide::Guide;
use super::idiom::{Backing, Fits, Idiom, Use, Way};
use super::plan::SongPlan;
use super::writer::{Kind, Note};

/// The song's clock: a sixteenth in seconds, and where a note written on a sixteenth (counted from the song's
/// start) sounds with the theme's swing, in sixteenths.
pub struct Clock<'a> {
    pub s16: f64,
    pub swung: &'a dyn Fn(f64) -> f64,
}

impl Clock<'_> {
    /// When sixteenth `s` sounds, seconds.
    pub fn at(&self, s: i64) -> f64 {
        (self.swung)(s as f64) * self.s16
    }
}

/// How deep a vibraphone's motor waves the part's notes, as a vibrato in cents: about as deep as it turns by itself.
const MOTOR_CENTS: f64 = 10.0;

/// The strengths a written note is played at: a backing note, a plain note, a hit's push, a heavy hit.
pub const STRENGTHS: [f64; 4] = [0.6, 0.75, 0.9, 1.0];

/// A note's level over the fighter's usual tune level, dB.
pub mod db {
    /// A held backing note.
    pub const BACKING: f64 = -4.0;
    /// A note of a bass line.
    pub const BASS: f64 = -3.0;
    /// A strong hit's push on the note it lands on (an ordinary hit pushes less, by its damage).
    pub const STRONG: f64 = 1.5;
    /// A heavy hit's note and the K.O.'s: the top of the window.
    pub const HEAVY: f64 = 3.0;
    /// A held backing note struck again.
    pub const RESTRIKE: f64 = -1.0;
    /// A grace note.
    pub const GRACE: f64 = -3.0;
    /// How far under the chord's own level each note of a chord of so many notes sits, so that the chord as a
    /// whole is as loud as one note at that level.
    pub const CHORD: [f64; 5] = [0.0, 0.0, 2.6, 4.3, 5.4];
    /// The other notes of a chord a heavy hit strikes, under its top note.
    pub const ROLLED: f64 = -6.0;
    /// The notes that sound with a tune note (a chord rolled under it, the octave under it), all of them together,
    /// under that note: the note with them is 1.5 dB over the note alone, so a heavy hit's stays inside the window.
    pub const UNDER: f64 = -4.0;
    /// The plucks of a tremolo after its first.
    pub const TREM: f64 = -1.5;
    /// The lowest a note of a chord goes.
    pub const FLOOR: f64 = -12.0;
}

/// The share of tune notes that may carry a showy way at ramp `r`: none in the first third, then from a sixth to
/// four in ten (never two in a row, so about a third of all the part's notes at the most).
fn share(r: f64) -> f64 {
    if r < 1.0 / 3.0 {
        0.0
    } else {
        0.16 + 0.26 * (r - 1.0 / 3.0) / (2.0 / 3.0)
    }
}

/// The share of tune notes that may carry a showy way in a Bar Fight at ramp `r`: a quarter from the first turn on,
/// so the instruments show what they can before anybody scrolls on, up to seven in ten in the last ones.
fn bold_share(r: f64) -> f64 {
    0.25 + 0.45 * r
}

/// Whether a played note stands out: a special technique, a slide of its pitch, a wah.
pub fn showy(play: &Play) -> bool {
    use Technique::{
        Arco, BackTongue, Breath, BrushTap, CrossStick, Fingers, Hammer, Martele, Nails, Normal, Picked, Pizzicato,
        SoftTongue, Spiccato, Subtone, Thumb,
    };
    !matches!(
        play.technique,
        Normal
            | CrossStick
            | BrushTap
            | SoftTongue
            | Breath
            | BackTongue
            | Subtone
            | Arco
            | Martele
            | Pizzicato
            | Spiccato
            | Fingers
            | Thumb
            | Nails
            | Picked
            | Hammer
    ) || play.bend.is_some()
        || play.scoop.is_some()
        || play.mute == Mute::Plunger
        // a bow by the bridge
        || play.position.is_some_and(|at| at < 0.1)
}

/// A way that plucks or strikes the string: no slur leads into it, and no grace note.
fn struck(way: &Way) -> bool {
    use Technique::{ColLegno, LeftHandPizz, PinchHarmonic, Pizzicato, Plucked, Pop, Slap, SnapPizz};
    matches!(
        way,
        Way::Tech(Pizzicato | SnapPizz | LeftHandPizz | ColLegno | Slap | Pop | PinchHarmonic | Plucked)
            | Way::Dead
            | Way::Chime
            | Way::Trem
    )
}

/// A note while the performer works on it.
#[derive(Clone, Debug)]
struct Work {
    /// Its sixteenth and its length in sixteenths, as written.
    s: i64,
    len: i64,
    /// When it starts and when its room ends, seconds.
    t: f64,
    end: f64,
    midi: i32,
    src: Kind,
    kind: NoteKind,
    hit: Option<Grade>,
    damage: f64,
    first: bool,
    last: bool,
    peak: bool,
    grace: Option<i32>,
    /// A chord's other notes, or the chord notes a rolled chord may add under a tune note.
    with: Vec<i32>,
    /// The ways it is played, and whether it is slurred from the note before.
    ways: Vec<Way>,
    slur: bool,
    /// Its accent where the performer set one (a re-strike's).
    accent: Option<f64>,
    /// A drum's stroke: how hard it is written.
    vel: Option<f64>,
    /// A backing hit's note (the writer's [`Note::tap`]): plain, at the backing level and the fighter's slider.
    tap: bool,
}

impl Work {
    fn of(n: &Note, clock: &Clock, kind: Option<NoteKind>) -> Work {
        // a backing hit's note sounds on its moment; one that strikes the held note again is a re-strike
        let kind = kind.or(n.tap.filter(|tap| tap.restrike).map(|_| NoteKind::Restrike));
        Work {
            s: n.s,
            len: n.len,
            t: n.tap.map_or_else(|| clock.at(n.s), |tap| tap.t),
            end: clock.at(n.s + n.len),
            midi: n.midi,
            src: n.kind,
            kind: kind.unwrap_or(match n.kind {
                Kind::Tune => NoteKind::Tune,
                Kind::Backing => NoteKind::Backing,
                Kind::Bass => NoteKind::Bass,
                Kind::Chord => NoteKind::Chord,
            }),
            hit: n.hit,
            damage: n.damage,
            first: n.first,
            last: n.last,
            peak: n.peak,
            grace: n.grace,
            with: n.with.clone(),
            ways: Vec::new(),
            slur: false,
            accent: None,
            vel: n.strength,
            tap: n.tap.is_some(),
        }
    }

    fn heavy(&self) -> bool {
        matches!(self.kind, NoteKind::Heavy | NoteKind::Ko)
    }

    fn showy(&self) -> bool {
        self.heavy() || self.ways.iter().any(Way::showy)
    }
}

/// What the performer knows of the fight around a part.
struct Stage<'a> {
    sheet: &'a Idiom,
    guide: &'a Guide,
    clock: &'a Clock<'a>,
    /// The ramp (0 at FIGHT!, 1 at the K.O.) at a sixteenth, and the number of the fighter's phrase a bar is in
    /// with whether the fighter has the tune there.
    ramp: &'a dyn Fn(i64) -> f64,
    phrase: &'a dyn Fn(i64) -> Option<usize>,
    /// The fighter's usual hit's damage.
    usual: f64,
    /// Which of the sheet's quiet colours the fight starts its turns with.
    turn: usize,
    /// The fighter's "Backing hits" tuning, in dB around the backing level.
    hits_db: f64,
    /// It plays a Bar Fight's turns ([`Take::bold`]).
    bold: bool,
}

impl Stage<'_> {
    fn level(&self, s: i64) -> usize {
        let r = (self.ramp)(s);
        if self.bold {
            // the middle level's techniques from the start, all of them in the second half
            return if r < 0.5 { 1 } else { 2 };
        }
        ((r * 3.0) as usize).min(2)
    }

    /// The share of tune notes that may carry a showy way at sixteenth `s`.
    fn share(&self, s: i64) -> f64 {
        let r = (self.ramp)(s);
        if self.bold { bold_share(r) } else { share(r) }
    }

    /// The sheet's ways the ramp has reached at level `lvl`, the latest level's first.
    fn uses(&self, lvl: usize) -> Vec<Use> {
        let sheet = self.sheet;
        let mut out = Vec::new();
        for (i, list) in [sheet.heavy, sheet.middle, sheet.light].into_iter().enumerate() {
            let own = 2 - i;
            if own > lvl {
                continue;
            }
            out.extend(list.iter().copied().filter(|u| {
                let left_out = match u.way {
                    Way::Tech(t) | Way::Tongue(t) => self.guide.left_out.contains(&t),
                    _ => false,
                };
                !left_out && (!u.only || own == lvl)
            }));
        }
        out
    }

    /// How fast the motor turns at sixteenth `s`, waves a second (the newest level's), where the sheet has one.
    fn motor(&self, s: i64) -> Option<f64> {
        self.uses(self.level(s)).iter().find_map(|u| match u.way {
            Way::Motor(hz) => Some(hz),
            _ => None,
        })
    }

    fn fits(&self, notes: &[Work], i: usize, on: Fits) -> bool {
        let w = &notes[i];
        if w.heavy() || w.kind == NoteKind::Restrike || w.tap {
            return false;
        }
        let tune = w.src == Kind::Tune;
        // a held note a backing hit cuts short keeps to plain playing: a slow-speaking colour (a subtone) would
        // hardly sound in what is left of it
        if notes.get(i + 1).is_some_and(|n| n.tap && n.s < w.s + 4) {
            return false;
        }
        let prev = i.checked_sub(1).map(|j| &notes[j]);
        let rest_after = notes.get(i + 1).is_none_or(|n| n.s > w.s + w.len);
        match on {
            Fits::Joined => prev.is_some_and(|p| {
                p.src == w.src
                    && p.s + p.len == w.s
                    && (p.midi - w.midi).abs() <= 7
                    && p.hit.is_none()
                    && w.hit.is_none()
                    && !p.heavy()
                    && !w.first
            }),
            Fits::Backing => !tune,
            Fits::LongBacking => !tune && w.len >= 6,
            Fits::Tune => tune,
            Fits::LongTune => tune && w.len >= 4,
            Fits::Peak => tune && w.peak,
            Fits::PhraseEnd => tune && w.last && w.len >= 3,
            Fits::PhraseStart => tune && w.first,
            Fits::Short => tune && w.len <= 2 && rest_after,
            Fits::Run => tune && prev.is_some_and(|p| p.src == Kind::Tune && w.s - p.s == 1),
        }
    }

    /// Every note's ways but the showy ones: the phrase's colour, slurs, starts, swells, vibrato, stops.
    fn plain_ways(&self, notes: &mut [Work]) {
        for i in 0..notes.len() {
            if notes[i].heavy() || notes[i].kind == NoteKind::Restrike || notes[i].tap {
                continue;
            }
            let (s, src, hit) = (notes[i].s, notes[i].src, notes[i].hit);
            let (bar, lvl) = (s.div_euclid(16), self.level(s));
            let uses = self.uses(lvl);
            let fit = |on: Fits| self.fits(notes, i, on);
            let mut ways: Vec<Way> = Vec::new();
            let mut slur = false;
            // the quiet colour of the phrase: every other phrase of the light level, the sheet's colours in turn
            let colours: Vec<Way> = uses
                .iter()
                .filter(|u| {
                    let colour = matches!(
                        u.way,
                        Way::Mute(_)
                            | Way::Tech(_)
                            | Way::Bow(_)
                            | Way::Pluck(_)
                            | Way::At(_)
                            | Way::Soft
                            | Way::Stops(_)
                            | Way::Reg(_)
                            | Way::Mallet(_)
                    );
                    u.only && colour && fit(u.on)
                })
                .map(|u| u.way)
                .collect();
            if let (false, Some(n)) = (colours.is_empty(), (self.phrase)(bar))
                && n % 2 == 1
            {
                ways.push(colours[(n / 2 + self.turn) % colours.len()]);
            }
            let run = uses
                .iter()
                .find(|u| matches!(u.way, Way::Tongue(_)) && u.on == Fits::Run && fit(Fits::Run));
            if let Some(u) = run {
                // a double-tongued run: the "k" on the second of two sixteenths
                ways.push(u.way);
            } else if let Some(join) = uses.iter().find(|u| matches!(u.way, Way::Slur | Way::Hammer))
                && fit(Fits::Joined)
                && !ways.iter().any(struck)
                && match src {
                    // the tune tongues its beats and slurs into the notes between them
                    Kind::Tune => s.rem_euclid(4) != 0,
                    Kind::Backing => true,
                    Kind::Bass | Kind::Chord => false,
                }
            {
                slur = true;
                // a plucked string joins with a hammer-on or a pull-off
                if join.way == Way::Hammer {
                    ways.push(Way::Hammer);
                }
            }
            let free = hit.is_none() && !slur;
            // a start the level alone has (a breath start) comes before the standing one (a soft start)
            let mut order: Vec<&Use> = uses.iter().collect();
            order.sort_by_key(|u| !(u.only && matches!(u.way, Way::Tongue(_))));
            for u in order {
                let fits = fit(u.on);
                match u.way {
                    Way::Tongue(_) if u.on == Fits::Run => {}
                    // bowed is how a bass's note sounds, whether a hit lands on it or not
                    Way::Tongue(Technique::Arco) => {
                        if fits && !ways.iter().any(|w| matches!(w, Way::Tongue(_) | Way::Tech(_))) {
                            ways.push(u.way);
                        }
                    }
                    // a breath start on every other bar's long note; a soft start on the backing notes
                    Way::Tongue(_) if u.only => {
                        if fits && free && bar % 2 == 0 && !ways.iter().any(|w| matches!(w, Way::Tongue(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Tongue(_) => {
                        if fits && free && !ways.iter().any(|w| matches!(w, Way::Tongue(_) | Way::Tech(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Sforzando => {
                        if fits && hit.is_none() && bar % 2 == 1 {
                            ways.push(u.way);
                        }
                    }
                    Way::Swell => {
                        if fits && hit.is_none() && bar % 2 == 0 {
                            ways.push(u.way);
                        }
                    }
                    Way::Vibrato(c) => {
                        if fits {
                            // the vibrato grows with the ramp
                            ways.push(Way::Vibrato(if lvl == 2 { c * 1.4 } else { c }));
                        }
                    }
                    Way::Stop | Way::Staccato | Way::Sostenuto if fits => ways.push(u.way),
                    // how the string is plucked, an organ's stops, an accordion's register: the newest level's
                    // on every note it fits, unless the phrase has its own colour
                    Way::Pluck(_) if !u.only => {
                        if fits && !ways.iter().any(|w| matches!(w, Way::Pluck(_) | Way::Tech(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Stops(set) if !u.only && !set.showy() => {
                        if fits && !ways.iter().any(|w| matches!(w, Way::Stops(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Reg(_) if !u.only => {
                        if fits && !ways.iter().any(|w| matches!(w, Way::Reg(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Mallet(_) if !u.only => {
                        if fits && !ways.iter().any(|w| matches!(w, Way::Mallet(_))) {
                            ways.push(u.way);
                        }
                    }
                    Way::Pedal(_) => {
                        if fits && !slur && !ways.iter().any(|w| matches!(w, Way::Pedal(_))) {
                            ways.push(u.way);
                        }
                    }
                    // the swell box: every long chord under the other's tune, every other bar's long tune note
                    Way::Box if fits && hit.is_none() && (src != Kind::Tune || bar % 2 == 0) => ways.push(u.way),
                    _ => {}
                }
            }
            notes[i].ways = ways;
            notes[i].slur = slur;
        }
    }

    /// Whether note `w` can take the showy way `way`: a rolled chord needs chord notes under it, an octave and a
    /// harmonic the string (or key) an octave down.
    fn can(&self, w: &Work, way: &Way) -> bool {
        match way {
            Way::Roll => !w.with.is_empty(),
            Way::Octave | Way::Chime => w.midi - 12 >= self.sheet.back.0.min(self.sheet.tune.0),
            _ => true,
        }
    }

    /// The showy ways: on tune notes, within the ramp's share, never two in a row, the least used first.
    fn showy_ways(&self, notes: &mut [Work]) {
        let all: Vec<Way> = [self.sheet.middle, self.sheet.heavy]
            .iter()
            .flat_map(|l| l.iter().map(|u| u.way))
            .collect();
        let mut used = vec![0usize; all.len()];
        let mut credit = 0.0f64;
        for i in 0..notes.len() {
            if notes[i].heavy() {
                // the heavy-hit sound stands out by itself: the note before it gives its way up
                if i > 0 && !notes[i - 1].heavy() && notes[i - 1].showy() {
                    notes[i - 1].ways.retain(|w| !w.showy());
                    credit += 1.0;
                }
                credit = (credit - 1.0).max(-2.0);
                continue;
            }
            if notes[i].src != Kind::Tune || notes[i].kind == NoteKind::Restrike {
                continue;
            }
            let s = notes[i].s;
            let share = self.share(s);
            credit = (credit + share).min(1.5);
            // (never two in a row, but where more than every other note is to be one)
            if i > 0 && notes[i - 1].showy() && share <= 0.5 {
                continue;
            }
            let uses = self.uses(self.level(s));
            let pick = uses
                .iter()
                .filter(|u| u.way.showy() && self.fits(notes, i, u.on) && self.can(&notes[i], &u.way))
                .filter(|u| {
                    // a place a phrase offers once (its top, its ends) is taken sooner than any long note
                    let place = matches!(u.on, Fits::Peak | Fits::PhraseEnd | Fits::PhraseStart);
                    credit >= if place { 0.4 } else { 1.0 }
                })
                .min_by_key(|u| all.iter().position(|w| *w == u.way).map_or(0, |j| used[j]));
            let Some(u) = pick else { continue };
            if let Some(j) = all.iter().position(|w| *w == u.way) {
                used[j] += 1;
            }
            credit -= 1.0;
            let w = &mut notes[i];
            match u.way {
                Way::Glide => {
                    w.slur = true;
                    w.ways.retain(|x| *x != Way::Hammer);
                }
                Way::Dead => {
                    // a dead note is struck: a hammered one of that length would not be heard
                    w.slur = false;
                    w.ways
                        .retain(|x| !matches!(x, Way::Staccato | Way::Stop | Way::Pedal(_) | Way::Hammer));
                }
                Way::Stops(_) => w.ways.retain(|x| !matches!(x, Way::Stops(_))),
                Way::At(_) => w.ways.retain(|x| !matches!(x, Way::At(_))),
                // a special technique takes the place of a start, and a plucked or struck string of the damping
                // hand too: it rings by itself
                Way::Tech(_) => {
                    let rings = struck(&u.way);
                    w.ways
                        .retain(|x| !matches!(x, Way::Tongue(_) | Way::Tech(_)) && !(rings && *x == Way::Stop));
                }
                Way::Wah => w.ways.retain(|x| !matches!(x, Way::Mute(_))),
                _ => {}
            }
            w.ways.push(u.way);
        }
    }

    /// The notes as played.
    fn render(&self, notes: &[Work]) -> Vec<WrittenNote> {
        let s16 = self.clock.s16;
        let round = |x: f64| (x * 1000.0).round() / 1000.0;
        // how the instrument sounds a chord: the time from one note to the next, and whether its hand strums
        let (spread, strum, under) = match self.sheet.backing {
            Backing::Chords {
                spread_ms,
                strum,
                under,
                ..
            } => (f64::from(spread_ms) / 1000.0, strum, f64::from(under)),
            _ => (0.0, false, 0.0),
        };
        let mut out: Vec<WrittenNote> = Vec::with_capacity(notes.len() * 2 + 8);
        // where the notes of the event before start in `out`, and which of them is its own note
        let (mut before, mut main): (usize, Option<usize>) = (0, None);
        for (i, w) in notes.iter().enumerate() {
            let next = notes.get(i + 1);
            let tied = next.is_some_and(|n| n.slur);
            let room = next.map_or(w.end, |n| n.t.min(w.end)) - w.t;
            let has = |way: Way| w.ways.contains(&way);
            let chord = w.src == Kind::Chord;
            let dur = if tied {
                room
            } else if has(Way::Dead) {
                (room * 0.5).min(0.07)
            } else if has(Way::Stop) {
                (room * 0.5).min(0.09)
            } else if has(Way::Staccato) {
                (room * 0.5).min(0.14)
            } else {
                match w.src {
                    // the bass line's air is written, and a chord rings until the next; a tune note leaves a hair
                    // before the next
                    Kind::Bass | Kind::Chord => room,
                    _ => room - if w.len >= 2 { 0.2 * s16 } else { 0.1 * s16 },
                }
            };
            let dur = round(dur.max(0.03));
            let (vel, accent, level) = match (w.kind, w.hit) {
                (NoteKind::Heavy | NoteKind::Ko, _) => (STRENGTHS[3], 1.0, db::HEAVY),
                // a backing hit: plain, at the backing level and the fighter's slider
                _ if w.tap => (STRENGTHS[0], 0.0, db::BACKING + self.hits_db),
                (NoteKind::Restrike, _) => (STRENGTHS[2], w.accent.unwrap_or(0.6), db::RESTRIKE),
                (_, hit) => {
                    let base = match w.src {
                        Kind::Tune => 0.0,
                        Kind::Backing => db::BACKING,
                        Kind::Chord => db::BACKING - under,
                        Kind::Bass => db::BASS,
                    };
                    let soft = if matches!(w.src, Kind::Backing | Kind::Chord) {
                        STRENGTHS[0]
                    } else {
                        STRENGTHS[1]
                    };
                    match hit {
                        Some(Grade::Plain) => {
                            // in proportion to the damage; an accent only from the fighter's usual hit up
                            let share = w.damage / self.usual.max(1e-9);
                            let accent = if share >= 1.0 - 1e-9 { 0.3 } else { 0.0 };
                            (STRENGTHS[1], accent, base + (0.75 * share).clamp(0.3, 1.2))
                        }
                        // a heavy hit whose own note the special move took: its push stays
                        Some(_) => (STRENGTHS[2], 0.6, base + db::STRONG),
                        None => (soft, 0.0, base),
                    }
                }
            };
            // a drum's stroke is as hard as it is written, and a hit of its fighter's strikes it harder
            let vel = match (w.vel, w.hit) {
                _ if w.heavy() || (w.kind == NoteKind::Restrike && !w.tap) => vel,
                (Some(own), _) if w.tap => own,
                (Some(own), None) => own,
                (Some(own), Some(_)) => own.max(vel),
                (None, _) => vel,
            };
            let mut play = Play::plain(f64::from(w.midi), dur, vel);
            play.accent = accent;
            play.tie = tied;
            if w.slur
                && let Some(p) = i.checked_sub(1).map(|j| &notes[j])
            {
                play.slur_from = Some(f64::from(p.midi));
            }
            for way in &w.ways {
                match *way {
                    Way::Slur | Way::Staccato | Way::Roll | Way::Octave | Way::Trem | Way::Coupler => {}
                    // (under every note: below)
                    Way::Motor(_) => {}
                    Way::Glide => {
                        play.bend = Some(Bend {
                            cents: 0.0,
                            at: 0.0,
                            over: (dur * 0.5).min(0.12),
                        });
                    }
                    Way::Swell => {
                        play.swell = Some(Swell {
                            from: 0.65,
                            to: 1.0,
                            over: dur,
                        });
                    }
                    Way::Sforzando => {
                        play.accent = play.accent.max(0.8);
                        play.swell = Some(Swell {
                            from: 1.0,
                            to: 0.6,
                            over: dur.min(0.18),
                        });
                    }
                    Way::Tongue(t) | Way::Pluck(t) => {
                        if play.slur_from.is_none() && play.technique == Technique::Normal {
                            play.technique = t;
                        }
                    }
                    Way::Tech(t) => play.technique = t,
                    Way::Hammer => {
                        if play.slur_from.is_some() {
                            play.technique = Technique::Hammer;
                        }
                    }
                    Way::Mute(m) => {
                        if play.mute == Mute::Open {
                            play.mute = m;
                        }
                    }
                    Way::Wah => {
                        play.mute = Mute::Plunger;
                        play.expression = Some(Swell {
                            from: 0.0,
                            to: 1.0,
                            over: dur * 0.7,
                        });
                    }
                    Way::Scoop(cents) => {
                        play.scoop = Some(Bend {
                            cents,
                            at: 0.0,
                            over: (dur * 0.4).min(0.12),
                        });
                    }
                    Way::Fall(cents) | Way::Doit(cents) => {
                        play.bend = Some(Bend {
                            cents,
                            at: dur * 0.5,
                            over: dur * 0.5,
                        });
                    }
                    Way::Bend(cents) => {
                        play.bend = Some(Bend {
                            cents,
                            at: dur * 0.6,
                            over: dur * 0.4,
                        });
                    }
                    Way::Slide(cents) => {
                        play.bend = Some(Bend {
                            cents,
                            at: 0.0,
                            over: dur,
                        });
                    }
                    Way::Hairpin(from, to) => play.swell = Some(Swell { from, to, over: dur }),
                    Way::Plunger(from, to) => {
                        play.mute = Mute::Plunger;
                        play.expression = Some(Swell {
                            from,
                            to,
                            over: dur * 0.8,
                        });
                    }
                    Way::Wobble(cents, hz) => play.vibrato = Some(Vibrato { cents, hz, wait: 0.0 }),
                    Way::BendUp(cents) => {
                        // the string is plucked under the note and pushed up to it
                        play.midi -= cents / 100.0;
                        play.bend = Some(Bend {
                            cents,
                            at: 0.0,
                            over: (dur * 0.4).min(0.15),
                        });
                    }
                    Way::Chime => {
                        // the string an octave under, touched in its middle: the written note, as a bell
                        play.midi -= 12.0;
                        play.technique = Technique::Harmonic(2);
                        play.slur_from = None;
                    }
                    Way::Vibrato(cents) => {
                        play.vibrato = Some(Vibrato {
                            cents,
                            hz: 5.5,
                            wait: 0.12,
                        });
                    }
                    Way::Stop | Way::Dead => {
                        if play.mute == Mute::Open {
                            play.mute = Mute::Choked;
                        }
                    }
                    Way::Bow(at) | Way::At(at) | Way::Vowel(at) => play.position = Some(at),
                    Way::Pedal(down) => {
                        // the pedal holds the note to the next one
                        play.pedals.sustain = down;
                        play.pedals.lift = Some(round(room.max(dur)));
                    }
                    Way::Soft => play.pedals.soft = true,
                    Way::Sostenuto => {
                        play.pedals.sostenuto = true;
                        play.pedals.lift = Some(round(room.max(dur)));
                    }
                    Way::Stops(set) => play.stops = Some(set.stops()),
                    Way::Box => {
                        play.expression = Some(Swell {
                            from: 0.3,
                            to: 1.0,
                            over: dur * 0.7,
                        });
                    }
                    Way::Reg(r) => play.register = Some(r),
                    Way::Mallet(m) => {
                        if play.mallet.is_none() {
                            play.mallet = Some(m);
                        }
                    }
                }
            }
            // a vibraphone's one motor turns under every bar: a struck-again and a heavy note wave with the others
            let motor = self.motor(w.s);
            if let Some(hz) = motor {
                play.vibrato = Some(Vibrato {
                    cents: MOTOR_CENTS,
                    hz,
                    wait: 0.0,
                });
            }
            // a kit's pieces are told apart by their numbers when the stroke is a stick's
            if self.sheet.kit().is_some_and(|kit| kit.stick) && play.mallet.is_none() {
                play.mallet = Some(Mallet::Stick);
            }
            // a flam's and a drag's grace strokes come before the beat: the note starts that much early, where the
            // note before leaves the room
            let early = match play.technique {
                Technique::Flam => FLAM_LEAD,
                Technique::Drag => DRAG_LEAD,
                _ => 0.0,
            };
            let early = if out.last().is_none_or(|p| p.t + 0.03 < w.t - early) {
                early
            } else {
                0.0
            };
            // a drum whose voice rolls a long note: a stroke stays a stroke unless the sheet asked for the roll
            if let Some(most) = self.sheet.kit().and_then(|kit| kit.stroke_ms) {
                let rolled = matches!(
                    play.technique,
                    Technique::Roll | Technique::PressRoll | Technique::OpenRoll
                );
                if !rolled {
                    play.dur = play.dur.min(f64::from(most) / 1000.0);
                }
            }
            // a string under the palm does not ring: a muted pluck is a short one, and cannot sing
            if play.mute == Mute::Muted && self.sheet.uses().any(|(_, u)| matches!(u.way, Way::Pluck(_))) {
                play.dur = play.dur.min(0.22);
                play.vibrato = None;
                // and it is plucked: a note hammered on under the palm is not heard
                play.slur_from = None;
                if play.technique == Technique::Hammer {
                    play.technique = Technique::Normal;
                }
            }
            if has(Way::Coupler) {
                let mut stops = play.stops.unwrap_or_else(Stops::grand);
                stops.octave = true;
                play.stops = Some(stops);
            }
            // the notes that sound with it: a chord's own, or a chord rolled under a tune note; an octave under
            let rolled = !chord && has(Way::Roll);
            let mut under: Vec<i32> = if chord || rolled { w.with.clone() } else { Vec::new() };
            let low = w.midi - 12;
            let octave = has(Way::Octave) && !under.contains(&low);
            // a rolled chord runs up to its note, where the note before leaves the room; else it sounds with it
            let roll = if spread > 0.0 { spread.max(0.02) } else { 0.03 };
            let lead = if rolled { roll * under.len() as f64 } else { 0.0 };
            let lead = if out.last().is_none_or(|p| p.t + 0.03 < w.t - lead) {
                lead
            } else {
                0.0
            };
            // a grace note: a quick step into the note, which is slurred on from it
            let glen = round((0.45 * s16).min(0.06));
            let grace = w
                .grace
                .filter(|_| !w.slur && !w.heavy() && w.kind != NoteKind::Restrike && !w.ways.iter().any(struck))
                .filter(|_| !chord && !rolled)
                // a bow needs some turns of the string to start it: under four of them the grace note never speaks
                .filter(|g| !self.sheet.bowed() || glen * bf_sound::synth::mtof(f64::from(*g)) >= 4.0)
                .filter(|_| out.last().is_none_or(|p| p.t + 0.03 < w.t - glen));
            // nothing sounds into the next note of a part: the notes before end where this one starts
            let start = if grace.is_some() { w.t - glen } else { w.t - lead };
            for p in &mut out[before..] {
                if p.t + p.play.dur > start {
                    p.play.dur = round((start - p.t).max(0.03));
                }
                if let Some(lift) = p.play.pedals.lift {
                    p.play.pedals.lift = Some(lift.min(round((start - p.t).max(0.03))));
                }
            }
            if let Some(p) = main.and_then(|j| out.get_mut(j)) {
                p.play.tie = play.slur_from.is_some() && grace.is_none();
            }
            before = out.len();
            if let Some(g) = grace {
                let mut first = Play::plain(f64::from(g), glen, STRENGTHS[0]);
                first.tie = true;
                first.vibrato = play.vibrato.filter(|_| motor.is_some());
                first.mute = match play.mute {
                    Mute::Choked | Mute::Plunger => Mute::Open,
                    m => m,
                };
                out.push(WrittenNote {
                    t: start,
                    play: first,
                    cap: glen + 0.1,
                    db: (level.min(0.0) + db::GRACE).max(-5.0),
                    kind: w.kind,
                    showy: false,
                });
                play.slur_from = Some(f64::from(g));
                if matches!(
                    play.technique,
                    Technique::SoftTongue
                        | Technique::Breath
                        | Technique::BackTongue
                        | Technique::Spiccato
                        | Technique::Martele
                        | Technique::Arco
                        | Technique::Fingers
                        | Technique::Thumb
                        | Technique::Nails
                        | Technique::Picked
                ) {
                    // on a plucked string the grace note is hammered on to the note
                    play.technique = if self.sheet.uses().any(|(_, u)| u.way == Way::Hammer) {
                        Technique::Hammer
                    } else {
                        Technique::Normal
                    };
                }
            }
            // the event's notes: `(when, the note, whether it is the event's own)`
            let mut event: Vec<(f64, WrittenNote, bool)> = Vec::new();
            let cap = |dur: f64| ((dur + 0.25) * 100.0).round() / 100.0;
            // one of the notes that sound with it, as the note itself is played
            let beside = |midi: i32, play: &Play| {
                let mut p = play.clone();
                p.midi = f64::from(midi) + (play.midi - play.midi.round());
                (p.slur_from, p.bend, p.scoop, p.tie) = (None, None, None, false);
                // (the motor is every bar's; a finger's, a lip's or a breath's vibrato is one note's)
                p.vibrato = play.vibrato.filter(|_| motor.is_some());
                if matches!(p.technique, Technique::Harmonic(_) | Technique::Hammer) {
                    p.technique = Technique::Normal;
                }
                p
            };
            let n = under.len() + 1;
            let heavy = w.heavy();
            if chord {
                // the chord as one: strummed down on the beats and up between them, rolled, or all at once
                play.together = n as u8;
                let up = strum && !heavy && w.kind != NoteKind::Restrike && w.s.rem_euclid(4) == 2;
                let each = if heavy {
                    level - 1.5
                } else {
                    level - db::CHORD[n.min(db::CHORD.len() - 1)]
                };
                under.push(w.midi);
                // (a quick chord is rolled quicker: the whole of it inside the first third of its room)
                let spread = spread.min(room / (3 * n) as f64);
                for (j, &m) in under.iter().enumerate() {
                    let own = m == w.midi;
                    let at = if up { n - 1 - j } else { j } as f64 * spread;
                    let p = if own { play.clone() } else { beside(m, &play) };
                    event.push((
                        w.t + at,
                        WrittenNote {
                            t: w.t + at,
                            cap: cap(p.dur),
                            play: p,
                            db: if own || !heavy { each } else { level + db::ROLLED }.clamp(db::FLOOR, db::HEAVY),
                            kind: if own { w.kind } else { NoteKind::Chord },
                            showy: false,
                        },
                        own,
                    ));
                }
            } else {
                let with = under.len() + usize::from(octave);
                let each =
                    (level + db::UNDER - 10.0 * bf_core::dmath::log10(with.max(1) as f64)).clamp(db::FLOOR, db::HEAVY);
                for (j, &m) in under.iter().enumerate() {
                    let at = w.t - lead * (under.len() - j) as f64 / under.len() as f64;
                    let p = beside(m, &play);
                    event.push((
                        at,
                        WrittenNote {
                            t: at,
                            cap: cap(p.dur),
                            play: p,
                            db: each,
                            kind: NoteKind::Chord,
                            showy: false,
                        },
                        false,
                    ));
                }
                if octave {
                    let p = beside(low, &play);
                    event.push((
                        w.t,
                        WrittenNote {
                            t: w.t,
                            cap: cap(p.dur),
                            play: p,
                            db: each,
                            kind: NoteKind::Chord,
                            showy: false,
                        },
                        false,
                    ));
                }
                // tremolo picking: the note plucked again as fast as the hand goes, while it lasts
                let per = round((s16 / 2.0).max(0.07));
                let plucks = if has(Way::Trem) {
                    (play.dur / per).floor() as usize
                } else {
                    0
                };
                let whole = play.dur;
                if plucks >= 3 {
                    play.dur = per;
                }
                event.push((
                    w.t - early,
                    WrittenNote {
                        t: w.t - early,
                        cap: cap(play.dur),
                        play: play.clone(),
                        // (a backing hit goes under the quiet floor when its fighter's slider asks for it)
                        db: level.clamp(if w.tap { -5.0 - HITS_LEVEL } else { -5.0 }, db::HEAVY),
                        kind: w.kind,
                        showy: w.ways.iter().any(Way::showy),
                    },
                    true,
                ));
                if plucks >= 3 {
                    for j in 1..plucks {
                        let mut p = beside(w.midi, &play);
                        p.accent = 0.0;
                        // the last pluck rings for what is left of the note
                        p.dur = if j + 1 == plucks {
                            round(whole - per * j as f64)
                        } else {
                            per
                        };
                        let at = w.t + per * j as f64;
                        event.push((
                            at,
                            WrittenNote {
                                t: at,
                                cap: cap(p.dur),
                                play: p,
                                db: (level + db::TREM).clamp(-5.0, db::HEAVY),
                                kind: w.kind,
                                showy: false,
                            },
                            false,
                        ));
                    }
                }
            }
            event.sort_by(|a, b| a.0.total_cmp(&b.0));
            main = None;
            for (_, note, own) in event {
                if own && main.is_none() {
                    main = Some(out.len());
                }
                out.push(note);
            }
        }
        out
    }
}

/// The part's notes with the fighter's heavy hits and re-strikes worked in: a heavy hit turns the note it lands on
/// into the heavy-hit note (or splits the note it lands inside, or adds a short one in a rest), each on the hit's
/// exact time; a strong hit inside a held backing note splits it into the note and its re-strike. The K.O. hit's
/// note ends the part.
fn with_hits(notes: &[Note], k: usize, map: &FightMap, sheet: &Idiom, clock: &Clock) -> Vec<Work> {
    let mut out: Vec<Work> = notes.iter().map(|n| Work::of(n, clock, None)).collect();
    for h in &map.hits[k] {
        if h.grade == Grade::Plain || map.in_move(k, h.t) {
            continue;
        }
        let heavy = h.grade == Grade::Heavy;
        let kind = if h.ko { NoteKind::Ko } else { NoteKind::Heavy };
        if h.ko {
            // the K.O. ends the part
            out.retain(|w| w.s < h.s16 || (w.s == h.s16 && w.t <= h.t + 1e-9));
        }
        if let Some(i) = out.iter().position(|w| w.s == h.s16) {
            if heavy {
                out[i].kind = kind;
                out[i].t = h.t;
                out[i].ways = sheet.heavy_hit.to_vec();
                out[i].grace = None;
                if h.ko {
                    out[i].len = 3;
                    out[i].end = h.t + 3.0 * clock.s16;
                } else if out[i].len < 2 {
                    // room for the sound, where the next note leaves it
                    let room = out.get(i + 1).map_or(2, |n| (n.s - h.s16).clamp(1, 2));
                    out[i].len = room;
                    out[i].end = clock.at(h.s16 + room);
                }
            }
            continue;
        }
        let inside = out.iter().position(|w| w.s < h.s16 && h.s16 < w.s + w.len);
        if let Some(i) = inside {
            let held = out[i].src != Kind::Tune;
            // a re-strike needs a held note that has sounded for an eighth
            if !heavy && (!held || h.s16 - out[i].s < 2) {
                continue;
            }
            let mut second = out[i].clone();
            second.s = h.s16;
            second.len = out[i].s + out[i].len - h.s16;
            second.t = h.t;
            second.kind = if heavy { kind } else { NoteKind::Restrike };
            second.hit = Some(h.grade);
            second.damage = h.damage;
            second.first = false;
            second.peak = false;
            second.grace = None;
            second.ways = if heavy { sheet.heavy_hit.to_vec() } else { Vec::new() };
            second.accent = Some(sheet.restrike);
            second.tap = false;
            if h.ko {
                second.len = 3;
                second.end = h.t + 3.0 * clock.s16;
            }
            out[i].len = h.s16 - out[i].s;
            out[i].end = h.t;
            out[i].last = false;
            out.insert(i + 1, second);
        } else if heavy {
            // between notes: a short extra note at the pitch of the note before
            let at = out.partition_point(|w| w.s < h.s16);
            let midi = at
                .checked_sub(1)
                .map(|j| out[j].midi)
                .or_else(|| out.first().map(|w| w.midi))
                .unwrap_or(sheet.centre);
            let len = if h.ko {
                3
            } else {
                out.get(at).map_or(2, |n| (n.s - h.s16).clamp(1, 2))
            };
            let note = Note {
                s: h.s16,
                len,
                midi,
                kind: Kind::Tune,
                hit: Some(h.grade),
                damage: h.damage,
                first: false,
                last: false,
                peak: false,
                grace: None,
                // the chord notes the note before had: a heavy hit may roll them under its own
                with: at.checked_sub(1).map(|j| out[j].with.clone()).unwrap_or_default(),
                strength: None,
                tap: None,
            };
            let mut w = Work::of(&note, clock, Some(kind));
            w.t = h.t;
            w.end = w.end.max(h.t + clock.s16);
            w.ways = sheet.heavy_hit.to_vec();
            out.insert(at, w);
        }
    }
    // a kit's heavy hit is struck on its own piece, whatever piece the note it landed on was
    if let Some(piece) = sheet.kit().and_then(|kit| kit.heavy) {
        for w in out.iter_mut().filter(|w| w.heavy()) {
            w.midi = piece;
        }
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    // a note the exact time of a hit moved past the next one's start gives way
    for i in 1..out.len() {
        if out[i - 1].end > out[i].t {
            out[i - 1].end = out[i].t.max(out[i - 1].t);
        }
    }
    out
}

/// Fighter `k`'s part as played: its written `notes` from FIGHT! to the K.O. with the fighter's hits worked in.
/// What a take asks of the performer for one fighter.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Take {
    /// The music seed: which of the sheet's quiet colours the fight starts its turns with.
    pub seed: u64,
    /// The fighter's "How showy" tuning: its technique a third of the ramp behind (-1) or ahead (+1), all fight.
    pub showy: i32,
    /// The fighter's "Backing hits" tuning: its backing hits' level in dB around the backing level.
    pub hits_db: f64,
    /// It plays a Bar Fight: a side has few bars to show itself, so its techniques come in from the first turn on and
    /// more of its notes carry one.
    pub bold: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn perform(
    notes: &[Note],
    k: usize,
    map: &FightMap,
    plan: &SongPlan,
    sheet: &Idiom,
    guide: &Guide,
    clock: &Clock,
    take: Take,
) -> Vec<WrittenNote> {
    let mut work = with_hits(notes, k, map, sheet, clock);
    // the technique ramp, a third of the way earlier or later by the fighter's "How showy" tuning
    let ramp = |s: i64| (plan.ramp(s as f64) + f64::from(take.showy) / 3.0).clamp(0.0, 1.0);
    // the number of the fighter's own phrase of its kind (tune or backing) a bar is in
    let phrase = |bar: i64| -> Option<usize> {
        let ph = plan.phrase_at(usize::try_from(bar).ok()?)?;
        let own = ph.tune == k;
        Some(
            plan.phrases
                .iter()
                .filter(|p| p.bar < ph.bar && (p.tune == k) == own)
                .count(),
        )
    };
    let stage = Stage {
        sheet,
        guide,
        clock,
        ramp: &ramp,
        phrase: &phrase,
        usual: map.usual(k),
        turn: (take.seed % 97) as usize + k,
        hits_db: take.hits_db,
        bold: take.bold,
    };
    stage.plain_ways(&mut work);
    stage.showy_ways(&mut work);
    let mut out = stage.render(&work);
    // nothing before FIGHT! (a chord rolled into the first note starts with it) and nothing after the K.O. (the
    // end of a strum or of a tremolo that the K.O. cuts)
    for n in &mut out {
        n.t = n.t.max(map.t_fight);
    }
    // (the K.O. hit's own time can be a hair past the K.O.'s: its note is the part's last)
    let end = out
        .iter()
        .filter(|n| n.kind == NoteKind::Ko)
        .map(|n| n.t)
        .fold(map.t_end, f64::max);
    out.retain(|n| n.t <= end + 1e-9);
    out
}

/// A victory solo as played: `notes` (from [`super::writer::write_solo`]) at the heavy end of the ramp.
pub fn perform_solo(notes: &[Note], sheet: &Idiom, guide: &Guide, clock: &Clock) -> Vec<WrittenNote> {
    perform_alone(notes, sheet, guide, clock, 1.0, Some(NoteKind::Solo))
}

/// A note whose way of playing is told: a Bar Fight's flights and strikes, which show a shot and not a tune.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    /// When it starts and how long it is, seconds.
    pub t: f64,
    pub dur: f64,
    pub midi: i32,
    /// The ways it is played.
    pub ways: Vec<Way>,
    /// Slurred on from the note before.
    pub slur: bool,
    /// The notes struck with it, under it.
    pub with: Vec<i32>,
    /// It is a blow: as hard as the instrument goes.
    pub hard: bool,
    /// Its level over what the performer gives it, dB.
    pub db: f64,
    /// Where it lies beside its side's place in the stereo, -1 to 1.
    pub pan: f64,
}

impl Told {
    /// The note `midi` at `t` for `dur` seconds, played plainly.
    pub fn plain(t: f64, dur: f64, midi: i32) -> Told {
        Told {
            t,
            dur,
            midi,
            ways: Vec::new(),
            slur: false,
            with: Vec::new(),
            hard: false,
            db: 0.0,
            pan: 0.0,
        }
    }
}

/// `notes` (in time order) as the instrument of `sheet` plays them, each with its place in the stereo beside its
/// side's. A way the instrument does not have is the caller's mistake: it is played as the voice takes it.
pub fn perform_told(notes: &[Told], sheet: &Idiom, guide: &Guide, clock: &Clock) -> Vec<(WrittenNote, f64)> {
    let work: Vec<Work> = notes
        .iter()
        .map(|n| Work {
            s: 0,
            // (a length only tells the performer how much air to leave after a note)
            len: ((n.dur / clock.s16).round() as i64).max(1),
            t: n.t,
            end: n.t + n.dur,
            midi: n.midi,
            src: if n.with.is_empty() { Kind::Tune } else { Kind::Chord },
            kind: if n.hard { NoteKind::Heavy } else { NoteKind::Tune },
            hit: None,
            damage: 0.0,
            first: false,
            last: false,
            peak: false,
            grace: None,
            with: n.with.clone(),
            ways: n.ways.clone(),
            slur: n.slur,
            accent: None,
            vel: None,
            tap: false,
        })
        .collect();
    let stage = Stage {
        sheet,
        guide,
        clock,
        ramp: &|_| 1.0,
        phrase: &|_| None,
        usual: 1.0,
        turn: 0,
        hits_db: 0.0,
        bold: false,
    };
    // a chord's or a tremolo's notes, and a flam's grace a moment before its beat, are their note's
    let of = |t: f64| notes.iter().rev().find(|n| n.t <= t + 0.04).or(notes.first());
    stage
        .render(&work)
        .into_iter()
        .map(|mut n| {
            let told = of(n.t);
            n.db += told.map_or(0.0, |told| told.db);
            let pan = told.map_or(0.0, |told| told.pan);
            (n, pan)
        })
        .collect()
}

/// `notes` as played on their own, with no fight around them (a solo, Bar Fight's opening), at point `ramp` of the
/// technique ramp; every note of kind `kind`, else of its written kind.
pub fn perform_alone(
    notes: &[Note],
    sheet: &Idiom,
    guide: &Guide,
    clock: &Clock,
    ramp: f64,
    kind: Option<NoteKind>,
) -> Vec<WrittenNote> {
    let mut work: Vec<Work> = notes.iter().map(|n| Work::of(n, clock, kind)).collect();
    let stage = Stage {
        sheet,
        guide,
        clock,
        ramp: &|_| ramp,
        phrase: &|_| None,
        usual: 1.0,
        turn: 0,
        hits_db: 0.0,
        bold: false,
    };
    stage.plain_ways(&mut work);
    stage.showy_ways(&mut work);
    stage.render(&work)
}

#[cfg(test)]
mod tests {
    use super::super::guide::{ALL, GENERAL, JAZZ};
    use super::super::idiom::sheet;
    use super::super::writer::tests::{Case, case};
    use super::super::writer::write_parts;
    use super::*;

    fn played(c: &Case, guide: &Guide, seed: u64) -> [Vec<WrittenNote>; 2] {
        let parts = write_parts(&c.brief(guide, seed, [None, None]));
        let s16 = c.grid.s16;
        let clock = Clock { s16, swung: &|s| s };
        [0, 1].map(|k| match sheet(c.names[k]) {
            Some(sh) => perform(
                &parts[k],
                k,
                &c.map,
                &c.plan,
                sh,
                guide,
                &clock,
                Take {
                    seed,
                    ..Take::default()
                },
            ),
            None => Vec::new(),
        })
    }

    fn share_in(notes: &[WrittenNote], a: f64, z: f64) -> f64 {
        let span: Vec<&WrittenNote> = notes.iter().filter(|n| a <= n.t && n.t < z).collect();
        span.iter().filter(|n| showy(&n.play)).count() as f64 / span.len().max(1) as f64
    }

    /// "How showy": a step up plays more of the fight's notes in showy ways and a step down fewer.
    #[test]
    fn how_showy_moves_the_share_of_showy_notes() {
        for (names, guide) in [(["TRUMPET", "CLARINET"], &JAZZ), (["CLARINET", "TUBA"], &GENERAL)] {
            for k in 0..2 {
                let share = |step: i32| -> f64 {
                    let (mut on, mut all) = (0usize, 0usize);
                    for seed in 1u64..=5 {
                        let c = case(names, 30, seed, guide);
                        let parts = write_parts(&c.brief(guide, seed, [None, None]));
                        let clock = Clock {
                            s16: c.grid.s16,
                            swung: &|s| s,
                        };
                        let take = Take {
                            seed,
                            showy: step,
                            ..Take::default()
                        };
                        let sh = sheet(names[k]).expect("a sheet");
                        let part = perform(&parts[k], k, &c.map, &c.plan, sh, guide, &clock, take);
                        on += part.iter().filter(|n| showy(&n.play)).count();
                        all += part.len();
                    }
                    on as f64 / all.max(1) as f64
                };
                let (plainer, usual, showier) = (share(-1), share(0), share(1));
                assert!(
                    plainer < usual && usual < showier,
                    "{}: {plainer:.3}, {usual:.3}, {showier:.3}",
                    names[k]
                );
            }
        }
    }

    #[test]
    fn the_technique_ramp_rises_and_keeps_its_cap() {
        for (names, guide) in [(["TRUMPET", "CLARINET"], &JAZZ), (["CLARINET", "TUBA"], &GENERAL)] {
            for seed in [1u64, 2, 3, 4, 5] {
                let c = case(names, 30, seed, guide);
                let (a, z) = (c.map.t_fight, c.map.t_end);
                let third = (z - a) / 3.0;
                for (k, part) in played(&c, guide, seed).iter().enumerate() {
                    assert!(part.len() > 50, "{} plays {} notes", names[k], part.len());
                    // nothing showy at the start but a heavy hit's own sound
                    let start: Vec<WrittenNote> = part.iter().filter(|n| n.kind != NoteKind::Heavy).cloned().collect();
                    assert_eq!(share_in(&start, a, a + third), 0.0, "{} seed {seed}", names[k]);
                    let (early, late) = (share_in(part, a, a + third), share_in(part, z - third, z + 1.0));
                    let text: Vec<String> = part
                        .iter()
                        .map(|n| {
                            format!(
                                "{:.2} {:?} {} {:?} b{} s{} m{:?}",
                                n.t,
                                n.kind,
                                n.play.midi,
                                n.play.technique,
                                u8::from(n.play.bend.is_some()),
                                u8::from(n.play.scoop.is_some()),
                                n.play.mute
                            )
                        })
                        .collect();
                    assert!(
                        early < late,
                        "{} seed {seed}: {early} then {late}\n{}",
                        names[k],
                        text.join("\n")
                    );
                    assert!((0.08..=0.35).contains(&late), "{} seed {seed}: {late}", names[k]);
                    for w in part.windows(2) {
                        let heavies = w.iter().all(|n| matches!(n.kind, NoteKind::Heavy | NoteKind::Ko));
                        assert!(
                            heavies || !(showy(&w[0].play) && showy(&w[1].play)),
                            "{} two showy at {}",
                            names[k],
                            w[1].t
                        );
                        assert!(w[0].t <= w[1].t, "{} out of order at {}", names[k], w[1].t);
                        assert!(
                            w[0].t + w[0].play.dur <= w[1].t + 6e-4,
                            "{} overlaps at {}: {:?}",
                            names[k],
                            w[1].t,
                            w[0]
                        );
                    }
                }
            }
        }
    }

    /// A drum plays its strokes as hard as they are written (ghosts stay ghosts, a hit strikes harder), a kit's
    /// strokes name their pieces with the stick, a heavy hit lands on the kit's heavy piece in its heavy way, and the
    /// mallet fighters change mallets with the fight.
    #[test]
    fn a_drum_plays_its_strokes_as_written_and_the_mallets_change() {
        for names in [
            ["DRUMS", "TRUMPET"],
            ["SNARE DRUM", "BASS DRUM"],
            ["MARIMBA", "TIMPANI"],
            ["GLOCKENSPIEL", "BASS TRUMPET"],
        ] {
            for seed in 1u64..=4 {
                let c = case(names, 30, seed, &GENERAL);
                for (k, part) in played(&c, &GENERAL, seed).iter().enumerate() {
                    let sh = sheet(names[k]).unwrap();
                    assert!(part.len() > 50, "{} plays {} notes", names[k], part.len());
                    assert!(part.windows(2).all(|w| w[0].t <= w[1].t), "{} out of order", names[k]);
                    for n in part {
                        assert!(n.play.vel > 0.0 && n.play.vel <= 1.0);
                        assert!((db::FLOOR..=3.0).contains(&n.db), "{}", n.db);
                        assert!(n.t >= c.map.t_fight - DRAG_LEAD - 1e-9);
                    }
                    let Some(kit) = sh.kit() else {
                        // a mallet instrument: soft mallets early, hard ones late, none of a kit's sticks
                        let (a, z) = (c.map.t_fight, c.map.t_end);
                        let mallets = |from: f64, to: f64| -> Vec<Mallet> {
                            part.iter()
                                .filter(|n| from <= n.t && n.t < to)
                                .filter_map(|n| n.play.mallet)
                                .collect()
                        };
                        if matches!(names[k], "MARIMBA" | "GLOCKENSPIEL" | "TIMPANI") {
                            let (early, late) = (mallets(a, a + (z - a) / 3.0), mallets(z - (z - a) / 3.0, z + 1.0));
                            let (soft, hard) = match names[k] {
                                "MARIMBA" => (Mallet::SoftYarn, Mallet::HardYarn),
                                "GLOCKENSPIEL" => (Mallet::Rubber, Mallet::Brass),
                                _ => (Mallet::TimpaniSoft, Mallet::TimpaniHard),
                            };
                            assert!(
                                early.contains(&soft) && !early.contains(&hard),
                                "{} {early:?}",
                                names[k]
                            );
                            assert!(late.contains(&hard) && !late.contains(&soft), "{} {late:?}", names[k]);
                        }
                        continue;
                    };
                    assert!(
                        part.iter()
                            .all(|n| (n.play.mallet == Some(Mallet::Stick)) == kit.stick || !kit.stick)
                    );
                    if kit.stick {
                        assert!(part.iter().all(|n| n.play.mallet == Some(Mallet::Stick)));
                    }
                    // ghosts stay ghosts
                    if kit.grooves.iter().any(|g| g.iter().any(|x| x.2 < 35)) {
                        assert!(
                            part.iter().any(|n| n.play.vel < 0.35),
                            "{} has no ghost stroke",
                            names[k]
                        );
                    }
                    for n in part.iter().filter(|n| matches!(n.kind, NoteKind::Heavy | NoteKind::Ko)) {
                        assert_eq!(n.play.vel, 1.0);
                        if let Some(piece) = kit.heavy {
                            assert_eq!(n.play.midi, f64::from(piece));
                        }
                        for way in sh.heavy_hit {
                            if let Way::Tech(t) = way {
                                assert_eq!(n.play.technique, *t);
                            }
                        }
                    }
                    // a flam and a drag are played, and start ahead of the grid where there is room
                    let graced = part
                        .iter()
                        .filter(|n| matches!(n.play.technique, Technique::Flam | Technique::Drag))
                        .count();
                    assert!(graced >= 1, "{} plays no flam or drag", names[k]);
                }
            }
        }
    }

    /// The vibraphone: one motor under every note, slow at first and faster by the K.O., its chords ringing under the
    /// pedal, soft mallets early and hard ones late, a mallet stopping its short notes, and a bar bent by no more than a
    /// half step.
    #[test]
    fn a_vibraphone_waves_rings_and_bends() {
        let (mut bent, mut heavy, mut dead) = (0, 0, 0);
        for guide in [&GENERAL, &JAZZ] {
            for seed in 1u64..=4 {
                let c = case(["VIBRAPHONE", "TRUMPET"], 40, seed, guide);
                let [part, other] = played(&c, guide, seed);
                assert!(part.len() > 50, "{} notes", part.len());
                let (a, z) = (c.map.t_fight, c.map.t_end);
                let turns = |from: f64, to: f64| -> Vec<f64> {
                    part.iter()
                        .filter(|n| from <= n.t && n.t < to)
                        .map(|n| n.play.vibrato.expect("the motor turns under every note"))
                        .inspect(|v| assert!(v.cents == MOTOR_CENTS && v.wait == 0.0))
                        .map(|v| v.hz)
                        .collect()
                };
                let (early, late) = (turns(a, a + (z - a) / 4.0), turns(z - (z - a) / 4.0, z + 1.0));
                assert!(early.iter().all(|hz| *hz == 3.6), "{early:?}");
                assert!(late.iter().all(|hz| *hz == 6.0), "{late:?}");
                // (nobody else's part gets one)
                assert!(
                    other
                        .iter()
                        .all(|n| n.kind != NoteKind::Chord || n.play.vibrato.is_none())
                );
                for n in &part {
                    assert!((53.0..=89.0).contains(&n.play.midi), "{n:?}");
                    bent += usize::from(n.play.bend.is_some_and(|b| b.cents.abs() == 100.0));
                    assert!(n.play.bend.is_none_or(|b| b.cents.abs() <= 100.0));
                    heavy += usize::from(n.kind == NoteKind::Heavy);
                    dead += usize::from(n.play.technique == Technique::DeadStroke);
                }
                // the chords under the other's tune ring under the pedal (one a hit of its own cuts short is plain)
                let chords: Vec<&WrittenNote> = part
                    .iter()
                    .filter(|n| n.kind == NoteKind::Chord && n.play.together > 1)
                    .collect();
                let rung = chords.iter().filter(|n| n.play.pedals.sustain == 1.0).count();
                assert!(
                    chords.len() > 8 && 2 * rung >= chords.len(),
                    "{rung} of {}",
                    chords.len()
                );
                // (a heavy hit is struck hard whenever it lands)
                let mallets = |from: f64, to: f64, m: Mallet| {
                    part.iter()
                        .filter(|n| n.play.vel < 1.0)
                        .any(|n| from <= n.t && n.t < to && n.play.mallet == Some(m))
                };
                let third = (z - a) / 3.0;
                assert!(mallets(a, a + third, Mallet::SoftYarn) && !mallets(a, a + third, Mallet::HardYarn));
                assert!(
                    mallets(z - third, z + 1.0, Mallet::HardYarn) && !mallets(z - third, z + 1.0, Mallet::SoftYarn)
                );
            }
        }
        assert!(
            bent > 4 && heavy > 4 && dead > 4,
            "{bent} bent, {heavy} heavy, {dead} dead"
        );
    }

    #[test]
    fn no_guide_plays_a_technique_it_leaves_out() {
        for guide in ALL {
            for names in [
                ["TENOR SAX", "BASS GUITAR"],
                ["ELECTRIC", "FLUTE"],
                ["VIOLIN", "TROMBONE"],
            ] {
                for seed in 1u64..=3 {
                    let c = case(names, 30, seed, guide);
                    for (k, part) in played(&c, guide, seed).iter().enumerate() {
                        assert!(part.len() > 40, "{} {}", guide.name, names[k]);
                        for n in part {
                            // (a heavy hit's sound is the fighter's own voice, as its special moves are)
                            assert!(
                                matches!(n.kind, NoteKind::Heavy | NoteKind::Ko)
                                    || !guide.left_out.contains(&n.play.technique),
                                "{}: {} plays {:?}",
                                guide.name,
                                names[k],
                                n.play.technique
                            );
                            assert!((db::FLOOR..=3.0).contains(&n.db), "{}", n.db);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn backing_hits_play_at_the_backing_level_and_the_slider() {
        for (names, seed) in [
            (["TRUMPET", "CLARINET"], 2),
            (["PIANO", "TUBA"], 3),
            (["DRUMS", "VIOLIN"], 1),
        ] {
            let c = case(names, 30, seed, &JAZZ);
            let parts = write_parts(&c.brief(&JAZZ, seed, [None, None]));
            let clock = Clock {
                s16: c.grid.s16,
                swung: &|s| s,
            };
            for hits_db in [-6.0, 0.0, 2.5] {
                let mut heard = 0;
                for k in 0..2 {
                    let sh = sheet(names[k]).unwrap();
                    let take = Take {
                        seed,
                        hits_db,
                        ..Take::default()
                    };
                    let part = perform(&parts[k], k, &c.map, &c.plan, sh, &JAZZ, &clock, take);
                    for n in parts[k].iter().filter(|n| n.tap.is_some()) {
                        // (a heavy hit on the same sixteenth takes the note)
                        if c.map.hits[k].iter().any(|h| h.s16 == n.s && h.grade == Grade::Heavy) {
                            continue;
                        }
                        let t = n.tap.unwrap().t;
                        let w = part
                            .iter()
                            .find(|w| (w.t - t).abs() < 1e-9)
                            .unwrap_or_else(|| panic!("{} has no note on its backing hit at {t}", names[k]));
                        // (a chord's notes share its level, as every chord's do)
                        let want = if n.kind == Kind::Chord {
                            let all = n.with.len() + 1;
                            (db::BACKING + hits_db - db::CHORD[all.min(db::CHORD.len() - 1)]).max(db::FLOOR)
                        } else {
                            db::BACKING + hits_db
                        };
                        assert_eq!(w.db, want, "{} at {t}", names[k]);
                        assert_eq!(w.play.accent, 0.0);
                        assert!(!w.showy);
                        if sh.kit().is_none() {
                            assert_eq!(w.play.vel, STRENGTHS[0]);
                        }
                        heard += 1;
                    }
                }
                assert!(heard > 5, "{names:?}: {heard}");
            }
        }
    }

    #[test]
    fn every_note_is_in_the_fixed_sets_and_the_level_window() {
        let c = case(["TRUMPET", "TUBA"], 30, 9, &JAZZ);
        for (k, part) in played(&c, &JAZZ, 9).iter().enumerate() {
            let sh = sheet(c.names[k]).unwrap();
            for (i, n) in part.iter().enumerate() {
                assert!(STRENGTHS.contains(&n.play.vel), "{}", n.play.vel);
                assert!((-5.0..=3.0).contains(&n.db), "{}", n.db);
                assert!(n.play.dur >= 0.03 && n.cap > n.play.dur);
                assert!(!JAZZ.left_out.contains(&n.play.technique));
                assert!(n.play.midi >= f64::from(sh.back.0.min(sh.tune.0)) - 3.0);
                assert!(
                    n.play.midi <= f64::from(sh.tune.1),
                    "{} over the tune range",
                    n.play.midi
                );
                if let Some(from) = n.play.slur_from {
                    let p = &part[i - 1];
                    assert_eq!(from, p.play.midi, "a slur comes from the note before");
                    assert!(p.play.tie, "the note before a slur hands over");
                    assert!((p.t + p.play.dur - n.t).abs() < 0.02, "a slur has no gap");
                } else if i > 0 {
                    assert!(!part[i - 1].play.tie, "a tie needs a slur after it");
                }
            }
            // the light level's colours are heard, and gone by the last third
            let (a, z) = (c.map.t_fight, c.map.t_end);
            let muted = |n: &&WrittenNote| !matches!(n.play.mute, Mute::Open | Mute::Choked | Mute::Plunger);
            assert!(
                part.iter().filter(|n| n.t < a + (z - a) / 3.0).any(|n| muted(&n)),
                "{}",
                c.names[k]
            );
            assert!(!part.iter().filter(|n| n.t > a + (z - a) / 2.0).any(|n| muted(&n)));
        }
    }

    #[test]
    fn hits_push_restrike_and_play_the_heavy_sound() {
        let mut restrikes = 0;
        for seed in 1u64..=6 {
            let c = case(["TRUMPET", "CLARINET"], 30, seed, &JAZZ);
            let parts = played(&c, &JAZZ, seed);
            for (k, part) in parts.iter().enumerate() {
                let sh = sheet(c.names[k]).unwrap();
                for h in c.map.hits[k].iter().filter(|h| !c.map.in_move(k, h.t)) {
                    let on = part.iter().find(|n| (n.t - h.t).abs() < 1e-9);
                    match h.grade {
                        Grade::Heavy => {
                            let n =
                                on.unwrap_or_else(|| panic!("{} has no note on its heavy hit at {}", c.names[k], h.t));
                            assert_eq!(n.kind, if h.ko { NoteKind::Ko } else { NoteKind::Heavy });
                            assert_eq!((n.play.vel, n.play.accent, n.db), (1.0, 1.0, 3.0));
                            for way in sh.heavy_hit {
                                match way {
                                    Way::Tech(t) => assert_eq!(n.play.technique, *t),
                                    Way::Fall(c) => assert_eq!(n.play.bend.map(|b| b.cents), Some(*c)),
                                    Way::Scoop(c) => assert_eq!(n.play.scoop.map(|b| b.cents), Some(*c)),
                                    _ => {}
                                }
                            }
                        }
                        Grade::Strong => {
                            // on the grid: the tune note it lands on is pushed; inside a held note: a re-strike
                            if let Some(n) = on.filter(|n| n.kind == NoteKind::Restrike) {
                                restrikes += 1;
                                assert_eq!((n.db, n.play.accent), (db::RESTRIKE, sh.restrike));
                                let i = part.iter().position(|x| std::ptr::eq(x, n)).unwrap();
                                assert_eq!(part[i - 1].play.midi, n.play.midi, "a re-strike is the held note again");
                                assert!(part[i - 1].t + part[i - 1].play.dur <= n.t + 1e-9);
                            }
                        }
                        Grade::Plain => {}
                    }
                }
                for n in part.iter().filter(|n| n.kind == NoteKind::Tune) {
                    let s = (n.t / c.grid.s16).round() as i64;
                    let strong = c.map.hits_in(k, s, s + 1).iter().any(|h| h.grade == Grade::Strong);
                    if strong && (n.t - s as f64 * c.grid.s16).abs() < 1e-9 && n.play.slur_from.is_none() {
                        assert!(
                            n.db > 0.0 && n.play.accent > 0.0,
                            "{} strong hit at {} not pushed",
                            c.names[k],
                            n.t
                        );
                    }
                }
            }
            // the K.O.: the winner's (fighter 0's) last note
            let ko: Vec<&WrittenNote> = parts[0].iter().filter(|n| n.kind == NoteKind::Ko).collect();
            assert_eq!(ko.len(), 1);
            assert!(std::ptr::eq(ko[0], parts[0].last().unwrap()));
            assert!((ko[0].t - c.map.t_end).abs() < 1e-9);
            assert!(parts[1].iter().all(|n| n.kind != NoteKind::Ko && n.t < c.map.t_end));
        }
        assert!(restrikes >= 3, "{restrikes} re-strikes in six fights");
    }

    #[test]
    fn the_swing_moves_the_notes_and_not_the_heavy_hits() {
        let c = case(["TRUMPET", "CLARINET"], 30, 3, &JAZZ);
        let parts = write_parts(&c.brief(&JAZZ, 3, [None, None]));
        let s16 = c.grid.s16;
        let swing = |s: f64| {
            let beat = (s / 4.0).floor() * 4.0;
            let p = (s - beat) / 4.0;
            beat + 4.0
                * if p < 0.5 {
                    p * 2.0 * 0.62
                } else {
                    0.62 + (p - 0.5) * 2.0 * 0.38
                }
        };
        let straight = perform(
            &parts[0],
            0,
            &c.map,
            &c.plan,
            sheet("TRUMPET").unwrap(),
            &JAZZ,
            &Clock { s16, swung: &|s| s },
            Take {
                seed: 3,
                ..Take::default()
            },
        );
        let swung = perform(
            &parts[0],
            0,
            &c.map,
            &c.plan,
            sheet("TRUMPET").unwrap(),
            &JAZZ,
            &Clock { s16, swung: &swing },
            Take {
                seed: 3,
                ..Take::default()
            },
        );
        let off = |part: &[WrittenNote]| {
            part.iter()
                .filter(|n| n.kind == NoteKind::Tune && ((n.t / s16).round() - n.t / s16).abs() > 0.1)
                .count()
        };
        assert!(
            off(&swung) > off(&straight) + swung.len() / 6,
            "{} then {}",
            off(&straight),
            off(&swung)
        );
        let heavies = |part: &[WrittenNote]| -> Vec<f64> {
            part.iter().filter(|n| n.kind == NoteKind::Heavy).map(|n| n.t).collect()
        };
        assert!(!heavies(&straight).is_empty());
        assert_eq!(heavies(&straight), heavies(&swung));
    }

    #[test]
    fn a_solo_is_played_at_the_heavy_end() {
        let c = case(["CLARINET", "TRUMPET"], 28, 5, &GENERAL);
        let b = c.brief(&GENERAL, 5, [None, None]);
        let from = (c.plan.end_bar as i64 + 2) * 16;
        let solo = super::super::writer::write_solo(&b, 0, from, 3);
        let s16 = c.grid.s16;
        let out = perform_solo(
            &solo,
            sheet("CLARINET").unwrap(),
            &GENERAL,
            &Clock { s16, swung: &|s| s },
        );
        assert!(out.len() >= solo.len());
        assert!(
            out.iter()
                .all(|n| n.kind == NoteKind::Solo && n.t >= from as f64 * s16 - 0.07)
        );
        assert!(out.iter().any(|n| showy(&n.play)));
        assert!(out.iter().all(|n| matches!(n.play.mute, Mute::Open | Mute::Choked)));
    }
}
