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
//! - Strengths, accents and the shapes of bends and swells come from a small fixed set, so equal notes are built
//!   once. A note's place in the level window is its [`WrittenNote::db`], which the player applies as a gain.

use bf_sound::music::written::{NoteKind, WrittenNote};
use bf_sound::voice::engine2::play::{Bend, Mute, Play, Swell, Technique, Vibrato};

use super::fight_map::{FightMap, Grade};
use super::guide::Guide;
use super::idiom::{Fits, Idiom, Use, Way};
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

/// Whether a played note stands out: a special technique, a slide of its pitch, a wah.
pub fn showy(play: &Play) -> bool {
    use Technique::{Arco, BackTongue, Breath, Martele, Normal, Pizzicato, SoftTongue, Spiccato, Subtone};
    !matches!(
        play.technique,
        Normal | SoftTongue | Breath | BackTongue | Subtone | Arco | Martele | Pizzicato | Spiccato
    ) || play.bend.is_some()
        || play.scoop.is_some()
        || play.mute == Mute::Plunger
        // a bow by the bridge
        || play.position.is_some_and(|at| at < 0.1)
}

/// A way that plucks or strikes the string: no slur leads into it, and no grace note.
fn struck(way: &Way) -> bool {
    use Technique::{ColLegno, LeftHandPizz, Pizzicato, SnapPizz};
    matches!(way, Way::Tech(Pizzicato | SnapPizz | LeftHandPizz | ColLegno))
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
    /// The ways it is played, and whether it is slurred from the note before.
    ways: Vec<Way>,
    slur: bool,
    /// Its accent where the performer set one (a re-strike's).
    accent: Option<f64>,
}

impl Work {
    fn of(n: &Note, clock: &Clock, kind: Option<NoteKind>) -> Work {
        Work {
            s: n.s,
            len: n.len,
            t: clock.at(n.s),
            end: clock.at(n.s + n.len),
            midi: n.midi,
            src: n.kind,
            kind: kind.unwrap_or(match n.kind {
                Kind::Tune => NoteKind::Tune,
                Kind::Backing => NoteKind::Backing,
                Kind::Bass => NoteKind::Bass,
            }),
            hit: n.hit,
            damage: n.damage,
            first: n.first,
            last: n.last,
            peak: n.peak,
            grace: n.grace,
            ways: Vec::new(),
            slur: false,
            accent: None,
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
}

impl Stage<'_> {
    fn level(&self, s: i64) -> usize {
        (((self.ramp)(s) * 3.0) as usize).min(2)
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

    fn fits(&self, notes: &[Work], i: usize, on: Fits) -> bool {
        let w = &notes[i];
        if w.heavy() || w.kind == NoteKind::Restrike {
            return false;
        }
        let tune = w.src == Kind::Tune;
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
            if notes[i].heavy() || notes[i].kind == NoteKind::Restrike {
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
                .filter(|u| u.only && matches!(u.way, Way::Mute(_) | Way::Tech(_) | Way::Bow(_)) && fit(u.on))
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
            } else if uses.iter().any(|u| u.way == Way::Slur)
                && fit(Fits::Joined)
                && !ways.iter().any(struck)
                && match src {
                    // the tune tongues its beats and slurs into the notes between them
                    Kind::Tune => s.rem_euclid(4) != 0,
                    Kind::Backing => true,
                    Kind::Bass => false,
                }
            {
                slur = true;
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
                    Way::Stop if fits => ways.push(u.way),
                    _ => {}
                }
            }
            notes[i].ways = ways;
            notes[i].slur = slur;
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
            credit = (credit + share((self.ramp)(s))).min(1.5);
            if i > 0 && notes[i - 1].showy() {
                continue;
            }
            let uses = self.uses(self.level(s));
            let pick = uses
                .iter()
                .filter(|u| u.way.showy() && self.fits(notes, i, u.on))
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
                Way::Glide => w.slur = true,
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
        let mut out: Vec<WrittenNote> = Vec::with_capacity(notes.len() + 8);
        for (i, w) in notes.iter().enumerate() {
            let next = notes.get(i + 1);
            let tied = next.is_some_and(|n| n.slur);
            let room = next.map_or(w.end, |n| n.t.min(w.end)) - w.t;
            let stop = w.ways.contains(&Way::Stop);
            let dur = if tied {
                room
            } else if stop {
                (room * 0.5).min(0.09)
            } else {
                match w.src {
                    // the bass line's air is written; a tune note leaves a hair before the next
                    Kind::Bass => room,
                    _ => room - if w.len >= 2 { 0.2 * s16 } else { 0.1 * s16 },
                }
            };
            let dur = ((dur.max(0.03)) * 1000.0).round() / 1000.0;
            let (vel, accent, level) = match (w.kind, w.hit) {
                (NoteKind::Heavy | NoteKind::Ko, _) => (STRENGTHS[3], 1.0, db::HEAVY),
                (NoteKind::Restrike, _) => (STRENGTHS[2], w.accent.unwrap_or(0.6), db::RESTRIKE),
                (_, hit) => {
                    let base = match w.src {
                        Kind::Tune => 0.0,
                        Kind::Backing => db::BACKING,
                        Kind::Bass => db::BASS,
                    };
                    let soft = if w.src == Kind::Backing {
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
                    Way::Slur => {}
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
                    Way::Tongue(t) => {
                        if play.slur_from.is_none() && play.technique == Technique::Normal {
                            play.technique = t;
                        }
                    }
                    Way::Tech(t) => play.technique = t,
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
                    Way::Vibrato(cents) => {
                        play.vibrato = Some(Vibrato {
                            cents,
                            hz: 5.5,
                            wait: 0.12,
                        });
                    }
                    Way::Stop => {
                        if play.mute == Mute::Open {
                            play.mute = Mute::Choked;
                        }
                    }
                    Way::Bow(at) => play.position = Some(at),
                }
            }
            // a grace note: a quick step into the note, which is slurred on from it
            let glen = ((0.45 * s16).min(0.06) * 1000.0).round() / 1000.0;
            let grace = w
                .grace
                .filter(|_| !w.slur && !w.heavy() && w.kind != NoteKind::Restrike && !w.ways.iter().any(struck))
                // a bow needs some turns of the string to start it: under four of them the grace note never speaks
                .filter(|g| !self.sheet.bowed() || glen * bf_sound::synth::mtof(f64::from(*g)) >= 4.0)
                .filter(|_| out.last().is_none_or(|p| p.t + 0.03 < w.t - glen));
            // nothing sounds into the next note of a part: the one before ends where this one starts
            let start = if grace.is_some() { w.t - glen } else { w.t };
            if let Some(p) = out.last_mut() {
                if p.t + p.play.dur > start {
                    p.play.dur = ((start - p.t).max(0.03) * 1000.0).round() / 1000.0;
                }
                p.play.tie = play.slur_from.is_some() && grace.is_none();
            }
            if let Some(g) = grace {
                let mut first = Play::plain(f64::from(g), glen, STRENGTHS[0]);
                first.tie = true;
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
                ) {
                    play.technique = Technique::Normal;
                }
            }
            let t = w.t;
            out.push(WrittenNote {
                t,
                cap: ((play.dur + 0.25) * 100.0).round() / 100.0,
                play,
                db: level.clamp(-5.0, db::HEAVY),
                kind: w.kind,
            });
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
            };
            let mut w = Work::of(&note, clock, Some(kind));
            w.t = h.t;
            w.end = w.end.max(h.t + clock.s16);
            w.ways = sheet.heavy_hit.to_vec();
            out.insert(at, w);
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Take {
    /// The music seed: which of the sheet's quiet colours the fight starts its turns with.
    pub seed: u64,
    /// The fighter's "How showy" tuning: its technique a third of the ramp behind (-1) or ahead (+1), all fight.
    pub showy: i32,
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
    };
    stage.plain_ways(&mut work);
    stage.showy_ways(&mut work);
    stage.render(&work)
}

/// A victory solo as played: `notes` (from [`super::writer::write_solo`]) at the heavy end of the ramp.
pub fn perform_solo(notes: &[Note], sheet: &Idiom, guide: &Guide, clock: &Clock) -> Vec<WrittenNote> {
    let mut work: Vec<Work> = notes.iter().map(|n| Work::of(n, clock, Some(NoteKind::Solo))).collect();
    let stage = Stage {
        sheet,
        guide,
        clock,
        ramp: &|_| 1.0,
        phrase: &|_| None,
        usual: 1.0,
        turn: 0,
    };
    stage.plain_ways(&mut work);
    stage.showy_ways(&mut work);
    stage.render(&work)
}

#[cfg(test)]
mod tests {
    use super::super::guide::{GENERAL, JAZZ};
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
                Take { seed, showy: 0 },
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
                        let take = Take { seed, showy: step };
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
            Take { seed: 3, showy: 0 },
        );
        let swung = perform(
            &parts[0],
            0,
            &c.map,
            &c.plan,
            sheet("TRUMPET").unwrap(),
            &JAZZ,
            &Clock { s16, swung: &swing },
            Take { seed: 3, showy: 0 },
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
