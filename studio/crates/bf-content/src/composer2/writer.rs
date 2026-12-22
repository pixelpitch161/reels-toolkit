//! Step 3 of Composer 2: the writer. Both fighters' parts, written together, a bar at a time: the fighter whose
//! phrase it is gets the tune, the other a backing part that knows the tune it sits under.
//!
//! **The tune.** For each bar the writer takes the rhythm patterns the ramp allows from the style guide and picks the
//! one that meets the most of that bar's hits (a harder hit counts more, a light moment a quarter of a hit). Then
//! the rhythm bends to the hits: a note a sixteenth from a hit moves onto it, and a hit left over gets a note of its
//! own while the bar has room. The fighter's own shapes (its personality's motifs, or the fight's melody style) are
//! laid on that rhythm inside the idiom sheet's tune range. Beats one and three take chord notes, a phrase ends on a
//! chord note and a rest, wide leaps fold back, and no note is played twice in a row. The tune gets busier with the
//! ramp and never higher.
//!
//! **The backing part** is held chord notes that move by the smallest step (a sustaining instrument) or the style
//! guide's bass line (a bass-role fighter); it gets busier with the ramp too. A backing note never sits a semitone
//! from the tune for longer than a sixteenth.
//!
//! An instrument that plays chords (a guitar, a harp, a keyboard) backs with the chord in the guide's rhythm: its top
//! note moves as a held part's would, the notes under it are the chord's nearest, and no note of it grinds against
//! the tune. Under its own tune notes the writer also names the chord notes a rolled chord may add.
//!
//! A fighter the composer does not write (pinned, or not converted yet) is a [`Line`]: what it will sound on each
//! sixteenth. The written part keeps clear of it the same way.

use bf_core::harmony::{Harmony, parse_chord};
use bf_sound::music::Style;

use super::fight_map::{FightMap, Grade};
use super::guide::{BassStep, Beat, Guide};
use super::idiom::{Backing, Idiom, Kit, Way};
use super::plan::SongPlan;
use crate::personality::Personality;

/// What a written note is in its part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A note of the tune.
    Tune,
    /// A held backing note, or a short answer in the tune's rest.
    Backing,
    /// A note of a bass line.
    Bass,
    /// A chord of the backing part: its top note, with the rest of it in [`Note::with`].
    Chord,
}

/// A written note.
#[derive(Clone, Debug, PartialEq)]
pub struct Note {
    /// The sixteenth of the song it starts on.
    pub s: i64,
    /// Its length in sixteenths.
    pub len: i64,
    pub midi: i32,
    pub kind: Kind,
    /// The hardest of the fighter's own hits that land on its start, if any, and their damage together.
    pub hit: Option<Grade>,
    pub damage: f64,
    /// The first and the last tune note of a phrase, and its top note.
    pub first: bool,
    pub last: bool,
    pub peak: bool,
    /// A grace note in front of it, at this pitch.
    pub grace: Option<i32>,
    /// A chord's other notes, under its top note, low to high. Under a tune note of an instrument that plays
    /// chords: the chord notes a rolled chord may add there.
    pub with: Vec<i32>,
    /// A drum's stroke: how hard it is struck, 0 to 1 (`None` for every other note: the performer's strengths).
    pub strength: Option<f64>,
    /// A note the fighter's own hit or move added while it backs (the backing hits): when that moment happened, in
    /// seconds, and whether the note strikes the held note before it again (else it is an answer or a ghost stroke).
    pub tap: Option<Tap>,
}

/// A backing hit's note ([`Note::tap`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    /// When the hit or move happened, in seconds: the note sounds then.
    pub t: f64,
    /// It strikes the held note before it again.
    pub restrike: bool,
}

/// What a fighter the composer does not write sounds on a sixteenth of the song (`None`: nothing).
pub type Line<'a> = &'a dyn Fn(i64) -> Option<i32>;

/// What the writer is given.
pub struct Brief<'a> {
    pub map: &'a FightMap,
    pub plan: &'a SongPlan,
    /// The chords, the middle section's already in place.
    pub harmony: &'a Harmony,
    pub guide: &'a Guide,
    /// Each fighter's idiom sheet; `None` for one the composer does not write.
    pub sheets: [Option<&'a Idiom>; 2],
    pub people: [Option<&'a Personality>; 2],
    /// What a fighter without a sheet will sound.
    pub lines: [Option<Line<'a>>; 2],
    /// The fighter with the bass role, if any: its backing part is the bass line.
    pub bass: Option<usize>,
    /// The melody style: which shapes the tune favours.
    pub lean: Style,
    /// The music seed.
    pub seed: u64,
    /// Each fighter's "How busy" tuning: its tune and backing a level of busyness sparser (-1) or busier (+1) than
    /// the song plan's, all fight.
    pub busy: [i32; 2],
    /// Each fighter's backing hits: `Some(span)` when its ordinary hits and light moments add notes while it backs,
    /// at most one in each `span` sixteenths, and every ordinary hit on its own turn gets a note; `None`: off.
    pub backing: [Option<u8>; 2],
}

/// A number from 0 up to 1 for a seed, a fighter, a bar and a purpose: the same every time.
fn draw(seed: u64, k: usize, bar: i64, salt: u64) -> f64 {
    let mut z = seed
        .wrapping_add(0x9E37_79B9_7F4A_7C15)
        .wrapping_mul(0xBF58_476D_1CE4_E5B9)
        ^ (k as u64 + 1).wrapping_mul(0x94D0_49BB_1331_11EB)
        ^ (bar as u64).wrapping_mul(0xD6E8_FEB8_6659_FD93)
        ^ salt.wrapping_mul(0xA24B_AED4_963E_E407);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// The note of `xs` nearest `m` (the lower of two as near) that is not in `avoid`; of all of `xs` when every one is.
fn nearest(xs: &[i32], m: i32, avoid: &[i32]) -> Option<i32> {
    let pick = |skip: bool| {
        xs.iter()
            .copied()
            .filter(|x| !skip || !avoid.contains(x))
            .min_by_key(|x| ((x - m).abs(), *x))
    };
    pick(true).or_else(|| pick(false))
}

/// `n` steps along the sorted notes `xs` from the one nearest `m`, stopping at the ends.
fn step(xs: &[i32], m: i32, n: i32) -> i32 {
    let Some(from) = nearest(xs, m, &[]) else { return m };
    let i = xs.iter().position(|x| *x == from).unwrap_or(0) as i32;
    xs[(i + n).clamp(0, xs.len() as i32 - 1) as usize]
}

/// Whether two pitches grind: a semitone apart in any octave.
pub fn grinds(a: i32, b: i32) -> bool {
    matches!((a - b).rem_euclid(12), 1 | 11)
}

/// How much a hit pulls the rhythm toward it.
fn pull(grade: Grade, damage: f64, usual: f64) -> f64 {
    let size = if usual > 0.0 {
        (damage / usual).clamp(0.5, 3.0)
    } else {
        1.0
    };
    size * match grade {
        Grade::Plain => 1.0,
        Grade::Strong => 1.5,
        Grade::Heavy => 2.5,
    }
}

/// A light moment's pull: a quarter of an ordinary hit's.
const LIGHT: f64 = 0.25;
/// The most notes a tune bar holds at each level of busyness, hits' own notes included (with the backing hits on, a
/// landed hit gets its note past it).
const ROOM: [usize; 3] = [5, 8, 11];
/// A backing hit's ghost stroke on a drum, out of 1 (a groove stroke under 0.35 is a ghost).
const GHOST: f64 = 0.3;
/// How long a backing hit's answer lasts at the most, in sixteenths.
const ANSWER: i64 = 2;
/// The least of a held note left after an answer for it to come back, in sixteenths.
const RESUME: i64 = 3;
/// How long a wind's or a bowed string's held note sounds at the least before a backing hit cuts in, in
/// sixteenths (a held note cut to a sixteenth barely speaks on a slow-starting wind).
const HELD: i64 = 2;

struct Writer<'a> {
    b: &'a Brief<'a>,
    parts: [Vec<Note>; 2],
    /// Each fighter's last tune pitch, last rhythm, last backing pitch and how many phrases it has begun.
    cur: [i32; 2],
    last_cell: [Vec<u8>; 2],
    last_back: [Option<i32>; 2],
    phrases: [usize; 2],
}

impl<'a> Writer<'a> {
    fn new(b: &'a Brief<'a>) -> Writer<'a> {
        let centre = |k: usize| b.sheets[k].map_or(60, |s| s.centre);
        Writer {
            b,
            parts: [Vec::new(), Vec::new()],
            cur: [centre(0), centre(1)],
            last_cell: [Vec::new(), Vec::new()],
            last_back: [None, None],
            phrases: [0, 0],
        }
    }

    fn chord(&self, bar: i64) -> &str {
        let chords = &self.b.harmony.chords;
        &chords[(bar.max(0) as usize).min(chords.len() - 1)]
    }

    /// The scale over bar `bar`'s chord from `lo` to `hi` (every semitone where the harmony has no answer).
    ///
    /// In a minor key with a raised seventh (harmonic and melodic minor) the leading note is kept for the chords that
    /// hold it (the dominant); over every other chord the tune takes the natural seventh, as a player does.
    fn scale(&self, bar: i64, lo: i32, hi: i32) -> Vec<i32> {
        let h = self.b.harmony;
        let chord = self.chord(bar);
        let mut xs = match self.spelled(chord) {
            Some(pcs) => (lo..=hi).filter(|m| pcs.contains(&m.rem_euclid(12))).collect(),
            None => h.scale_notes(lo, hi, Some(chord)).unwrap_or_default(),
        };
        let leading = (h.key_pc + 11).rem_euclid(12);
        let minor = h.scale.contains(&3) && h.scale.contains(&11) && !h.scale.contains(&10);
        if minor && !h.chord_pcs(chord).is_ok_and(|pcs| pcs.contains(&leading)) {
            for m in &mut xs {
                if m.rem_euclid(12) == leading {
                    *m -= 1;
                }
            }
            xs.retain(|m| *m >= lo);
            xs.dedup();
        }
        if xs.is_empty() { (lo..=hi).collect() } else { xs }
    }

    /// The key's scale over `chord` as pitch classes, each note of the chord that the key lacks in the place of the
    /// key's note of the same letter: over D flat 7 in F minor the chord's C flat takes the place of C, over A7 in D
    /// minor C sharp the place of C, over a D flat chord in C minor D flat the place of D. (The harmony's own rule
    /// always raises the step under the chord's note, which is right for a raised note and leaves the step over a
    /// lowered one grinding a semitone above the band's chord: Aedan, 2026-12-03, "the contrabassoon sounds out of
    /// tune".) `None` for a scale that is not seven notes or a chord the harmony cannot read: the harmony's rule.
    fn spelled(&self, chord: &str) -> Option<Vec<i32>> {
        // the letters C D E F G A B, counted from 0, and their natural pitch classes
        const NATURAL: [i32; 7] = [0, 2, 4, 5, 7, 9, 11];
        let h = self.b.harmony;
        if h.scale.len() != 7 {
            return None;
        }
        let parsed = bf_core::harmony::parse_chord(chord).ok()?;
        let root_letter = "CDEFGAB".find(chord.chars().next()?)? as i32;
        // the key's own letter: a natural where there is one, else as keys are usually written (C sharp and G
        // sharp minor, D flat and A flat major, E flat, F sharp, B flat)
        let minor = h.scale.contains(&3);
        let tonic = match h.key_pc.rem_euclid(12) {
            1 => i32::from(!minor),
            3 => 2,
            6 => 3,
            8 => {
                if minor {
                    4
                } else {
                    5
                }
            }
            10 => 6,
            pc => NATURAL.iter().position(|n| *n == pc)? as i32,
        };
        // the key's notes by letter
        let mut pcs = [0i32; 7];
        for (i, step) in h.scale.iter().enumerate() {
            pcs[(tonic + i as i32).rem_euclid(7) as usize] = (h.key_pc + step).rem_euclid(12);
        }
        let key = pcs;
        for iv in parsed.intervals {
            let c = (parsed.root + iv).rem_euclid(12);
            if key.contains(&c) {
                continue;
            }
            // which letter over the chord's root the note is: its second, third, fourth, fifth, sixth or seventh
            let over = match iv.rem_euclid(12) {
                0 => 0,
                1 | 2 => 1,
                3 | 4 => 2,
                5 => 3,
                6..=8 => 4,
                9 => 5,
                _ => 6,
            };
            pcs[(root_letter + over).rem_euclid(7) as usize] = c;
        }
        Some(pcs.to_vec())
    }

    /// A pitch for a note of fighter `k` over the sixteenths `s..s + len`: the one of `pools` (tried in order)
    /// nearest `want` that is none of `avoid` and does not grind against the other fighter; where every pitch
    /// grinds, the note is cut short of the grind; `None` where even a sixteenth has no pitch.
    fn clear(&self, k: usize, s: i64, len: i64, want: i32, pools: &[&[i32]], avoid: &[i32]) -> Option<(i32, i64)> {
        let mut len = len;
        while len >= 1 {
            for pool in pools {
                let free: Vec<i32> = pool
                    .iter()
                    .copied()
                    .filter(|m| !avoid.contains(m) && !self.clashes(k, s, len, *m))
                    .collect();
                if let Some(m) = nearest(&free, want, &[]) {
                    return Some((m, len));
                }
            }
            len = if len > 2 { len / 2 } else { len - 1 };
        }
        None
    }

    /// Bar `bar`'s chord notes from `lo` to `hi` (the scale's where the range holds none).
    fn tones(&self, bar: i64, lo: i32, hi: i32) -> Vec<i32> {
        let xs = self.b.harmony.chord_tones(lo, hi, self.chord(bar)).unwrap_or_default();
        if xs.is_empty() { self.scale(bar, lo, hi) } else { xs }
    }

    /// What fighter `k` sounds on sixteenth `s`: its written note, or its line.
    fn sounds(&self, k: usize, s: i64) -> Option<i32> {
        // (a drum has no pitch to stay under or clear of)
        if self.kit(k).is_some() {
            return None;
        }
        if self.b.sheets[k].is_none() {
            return self.b.lines[k].and_then(|line| line(s));
        }
        self.parts[k]
            .iter()
            .rev()
            .take_while(|n| n.s + n.len + 32 > s)
            .find(|n| n.s <= s && s < n.s + n.len)
            .map(|n| n.midi)
    }

    /// Whether fighter `k` sounds a pitch on sixteenth `s` that grinds against `midi`: its written note (every
    /// note of a chord), or its line.
    fn grinds_on(&self, k: usize, s: i64, midi: i32) -> bool {
        if self.kit(k).is_some() {
            return false;
        }
        if self.b.sheets[k].is_none() {
            return self.b.lines[k]
                .and_then(|line| line(s))
                .is_some_and(|o| grinds(midi, o));
        }
        self.parts[k]
            .iter()
            .rev()
            .take_while(|n| n.s + n.len + 32 > s)
            .filter(|n| n.s <= s && s < n.s + n.len)
            .any(|n| grinds(midi, n.midi) || (n.kind == Kind::Chord && n.with.iter().any(|o| grinds(midi, *o))))
    }

    /// Whether a note of fighter `k` at `midi` over the sixteenths `s..s + len` would grind against the other
    /// fighter for more than a sixteenth.
    fn clashes(&self, k: usize, s: i64, len: i64, midi: i32) -> bool {
        (s..s + len).filter(|&x| self.grinds_on(1 - k, x, midi)).count() > 1
    }

    fn hit_on(&self, k: usize, s: i64) -> (Option<Grade>, f64) {
        let hits = self.b.map.hits_in(k, s, s + 1);
        (hits.iter().map(|h| h.grade).max(), hits.iter().map(|h| h.damage).sum())
    }

    fn note(&self, k: usize, s: i64, len: i64, midi: i32, kind: Kind) -> Note {
        let (hit, damage) = self.hit_on(k, s);
        Note {
            s,
            len: len.max(1),
            midi,
            kind,
            hit,
            damage,
            first: false,
            last: false,
            peak: false,
            grace: None,
            with: Vec::new(),
            strength: None,
            tap: None,
        }
    }

    /// Fighter `k`'s kit, if it is a drum.
    fn kit(&self, k: usize) -> Option<&'static Kit> {
        self.b.sheets[k].and_then(Idiom::kit)
    }

    /// The pitch of a drum's `piece` in bar `bar`: the piece itself, or for a drum tuned to the chord the chord's
    /// root (the lowest in the backing range) and so many semitones over it.
    fn piece(&self, k: usize, kit: &Kit, bar: i64, piece: i32) -> i32 {
        if !kit.tuned {
            return piece;
        }
        let lo = self.b.sheets[k].map_or(36, |s| s.back.0);
        let root = parse_chord(self.chord(bar)).map_or(lo, |c| lo + (c.root - lo).rem_euclid(12));
        root + piece
    }

    /// One bar of a drum's own phrase: the tune's rhythm (the guide's pattern bent onto the fighter's hits), the
    /// beats on the kit's beat pieces and the notes between moving over its fill pieces, down them in a phrase's
    /// last bar. The beats are struck hardest. The groove goes on under the phrase.
    #[allow(clippy::too_many_arguments)]
    fn drum_bar(
        &mut self,
        k: usize,
        kit: &Kit,
        bar: i64,
        pos: usize,
        bars: usize,
        level: usize,
        hits: bool,
    ) -> Vec<Note> {
        let (opening, closing) = (pos == 0, pos + 1 == bars);
        if opening {
            self.phrases[k] += 1;
        }
        let cell = self.rhythm(k, bar, level, closing, hits);
        let shape = self.contour(k, bar, cell.len());
        let b16 = bar * 16;
        let fills = kit.fills.len() as i32;
        let mut between = 0;
        let mut out = Vec::with_capacity(cell.len());
        for (i, &slot) in cell.iter().enumerate() {
            let piece = match slot % 8 {
                0 => kit.down,
                4 => kit.back,
                _ => {
                    let step = if closing { between } else { shape[i] };
                    between += 1;
                    kit.fills[step.rem_euclid(fills) as usize]
                }
            };
            let slot = i64::from(slot);
            let len = match cell.get(i + 1) {
                Some(next) => (i64::from(*next) - slot).min(6),
                None if closing => (14 - slot).clamp(1, 8),
                None => (16 - slot).min(4),
            };
            let mut n = self.note(k, b16 + slot, len, self.piece(k, kit, bar, piece), Kind::Tune);
            n.strength = Some(match slot % 4 {
                0 => 0.85,
                2 => 0.7,
                _ => 0.6,
            });
            out.push(n);
        }
        // under its own phrase a drum keeps time: the groove's strokes wherever the phrase has none, as backing
        // strokes (softer than the phrase's), each stroke over when the next begins
        let mut bed = self.groove_bar(k, kit, bar, level, closing);
        bed.retain(|g| out.iter().all(|n| n.s != g.s));
        out.extend(bed);
        out.sort_by_key(|n| n.s);
        for i in 1..out.len() {
            out[i - 1].len = out[i - 1].len.min(out[i].s - out[i - 1].s);
        }
        out
    }

    /// One bar of a drum's groove under the other fighter's tune, at busyness `level`. A phrase's last bar leaves
    /// its end to the tune's rest.
    fn groove_bar(&mut self, k: usize, kit: &Kit, bar: i64, level: usize, closing: bool) -> Vec<Note> {
        // the style's groove on this drum's pieces, each stroke as hard as the drum weighs it; else the drum's own
        let styled: Vec<(u8, i32, u8)>;
        let groove: &[(u8, i32, u8)] = match self.b.guide.groove {
            Some(groove) => {
                styled = groove[level]
                    .iter()
                    .filter_map(|&(slot, beat, hard)| {
                        let (piece, lean) = match beat {
                            Beat::Low => (kit.down, kit.leans[0]),
                            Beat::Back => (kit.back, kit.leans[1]),
                            Beat::Tick => (kit.tick, kit.leans[2]),
                        };
                        let hard = (u32::from(hard) * u32::from(lean) / 100) as u8;
                        (hard > 0).then_some((slot, piece, hard))
                    })
                    .collect();
                &styled
            }
            None => kit.grooves[level],
        };
        let b16 = bar * 16;
        let mut out = Vec::with_capacity(groove.len());
        for (i, &(slot, piece, hard)) in groove.iter().enumerate() {
            if closing && slot >= 12 {
                continue;
            }
            let end = groove.get(i + 1).map_or(16, |next| next.0);
            let len = i64::from(end - slot).min(4);
            let mut n = self.note(
                k,
                b16 + i64::from(slot),
                len,
                self.piece(k, kit, bar, piece),
                Kind::Backing,
            );
            n.strength = Some(f64::from(hard) / 100.0);
            out.push(n);
        }
        out
    }

    /// One bar of the chord as an arpeggio for fighter `k`, under the tune already written for this bar: the
    /// chord's notes up and back down through the backing range, in eighths, in sixteenths at the busiest level.
    /// No note of it grinds against the tune.
    fn arp_bar(&mut self, k: usize, bar: i64, level: usize, closing: bool) -> Vec<Note> {
        let sheet = self.b.sheets[k].expect("a written fighter");
        let (lo, hi) = sheet.back;
        let b16 = bar * 16;
        let step: i64 = if level == 2 && sheet.fastest <= self.b.map.s16 {
            1
        } else {
            2
        };
        let all = self.tones(bar, lo, hi);
        // from the chord note nearest the last note played, upward first
        let start = self.last_back[k].unwrap_or((lo + hi) / 2 - 4);
        let mut at = all.iter().position(|m| *m >= start).unwrap_or(0) as i64;
        let mut up = true;
        let mut out = Vec::new();
        let mut last = self.last_back[k];
        let end = if closing { 12 } else { 16 };
        // a quiet start: one note a beat at the lowest level, on the beat and after it
        let slots: Vec<i64> = if level == 0 {
            vec![0, 2, 4, 8, 10, 12]
        } else {
            (0..16).step_by(step as usize).collect()
        };
        for slot in slots.into_iter().filter(|s| *s < end) {
            let n = all.len() as i64;
            if n == 0 {
                break;
            }
            // the next chord note in the arpeggio's direction that does not grind against the tune
            let mut found = None;
            for _ in 0..n {
                at = at.clamp(0, n - 1);
                let m = all[at as usize];
                let turn = |at: &mut i64, up: &mut bool| {
                    if (*up && *at + 1 >= n) || (!*up && *at == 0) {
                        *up = !*up;
                    }
                    *at += if *up { 1 } else { -1 };
                };
                turn(&mut at, &mut up);
                if Some(m) != last && !(b16 + slot..b16 + slot + step).any(|s| self.grinds_on(1 - k, s, m)) {
                    found = Some(m);
                    break;
                }
            }
            let Some(m) = found else { continue };
            out.push(self.note(k, b16 + slot, step, m, Kind::Backing));
            last = Some(m);
        }
        self.last_back[k] = last;
        out
    }

    /// The rhythm of a tune bar: the guide's pattern that meets the most of the bar's hits, bent onto them.
    fn rhythm(&mut self, k: usize, bar: i64, level: usize, closing: bool, hits: bool) -> Vec<u8> {
        let (b, sheet) = (self.b, self.b.sheets[k].expect("a written fighter"));
        let b16 = bar * 16;
        let slow = sheet.fastest > b.map.s16;
        let limit: u8 = if closing { 10 } else { 15 };
        let mut weight = [0.0f64; 16];
        let mut landed = [false; 16];
        let mut light = [false; 16];
        if hits {
            let usual = b.map.usual(k);
            for h in b.map.hits_in(k, b16, b16 + 16) {
                let slot = (h.s16 - b16) as usize;
                weight[slot] += pull(h.grade, h.damage, usual);
                landed[slot] = true;
            }
            for m in b.map.lights_in(k, b16, b16 + 16) {
                let slot = (m.s16 - b16) as usize;
                if !landed[slot] {
                    weight[slot] += LIGHT;
                    light[slot] = true;
                }
            }
        }
        let cells = if closing {
            b.guide.closes[level]
        } else {
            b.guide.cells[level]
        };
        let thinned = |cell: &[u8]| -> Vec<u8> { cell.iter().copied().filter(|s| !slow || s % 2 == 0).collect() };
        let mut best: (f64, Vec<u8>) = (f64::NEG_INFINITY, Vec::new());
        for (i, cell) in cells.iter().enumerate() {
            let cell = thinned(cell);
            let mut score: f64 = cell.iter().map(|s| weight[*s as usize]).sum();
            if cell == self.last_cell[k] {
                score -= 1.5;
            }
            score += 0.8 * draw(b.seed, k, bar, 100 + i as u64);
            if score > best.0 {
                best = (score, cell);
            }
        }
        let mut cell = best.1;
        self.last_cell[k] = cell.clone();
        // the rhythm bends to the hits, the hardest first; then to the light moments, which only move a note
        let mut order: Vec<u8> = (0..16u8)
            .filter(|s| landed[*s as usize] || light[*s as usize])
            .collect();
        order.sort_by(|a, b| weight[*b as usize].total_cmp(&weight[*a as usize]).then(a.cmp(b)));
        let room = ROOM[level] - usize::from(closing);
        for slot in order {
            if slot > limit || cell.contains(&slot) {
                continue;
            }
            let fixed = |x: u8| landed[x as usize] || (light[slot as usize] && light[x as usize]);
            let near = cell.iter().position(|x| x.abs_diff(slot) == 1 && !fixed(*x));
            let crowded = slow && cell.iter().any(|x| x.abs_diff(slot) == 1);
            if let Some(i) = near {
                cell[i] = slot;
            } else if landed[slot as usize] && (cell.len() < room || self.b.backing[k].is_some()) && !crowded {
                cell.push(slot);
            }
            cell.sort_unstable();
            cell.dedup();
        }
        if slow {
            // no two notes a sixteenth apart on an instrument that cannot tongue them: the lighter one goes
            let mut i = 1;
            while i < cell.len() {
                if cell[i] - cell[i - 1] == 1 {
                    let drop = if weight[cell[i] as usize] > weight[cell[i - 1] as usize] {
                        i - 1
                    } else {
                        i
                    };
                    cell.remove(drop);
                } else {
                    i += 1;
                }
            }
        }
        if cell.is_empty() {
            cell.push(0);
        }
        cell
    }

    /// The shape of an opening bar of `n` notes, in steps of the scale (or of the chord, for broken chords) from
    /// its first note.
    fn contour(&self, k: usize, bar: i64, n: usize) -> Vec<i32> {
        let b = self.b;
        let motif = |i: usize| -> Vec<i32> {
            match b.people[k].filter(|p| !p.motifs.is_empty()) {
                Some(p) => {
                    let m = p.motifs[i % p.motifs.len()];
                    m.iter().map(|s| i32::from(s.deg) - i32::from(m[0].deg)).collect()
                }
                None => vec![0, 1, 2, 4, 3, 2, 1],
            }
        };
        let pick = (draw(b.seed, k, bar, 1) * 16.0) as usize;
        let mut c: Vec<i32> = match b.lean {
            Style::Signature => motif(pick),
            Style::Riff => {
                let head: Vec<i32> = motif(0).into_iter().take(4).collect();
                head.iter().cycle().take(n).copied().collect()
            }
            Style::Climbing => (0..n as i32).map(|i| i / 3 + i % 3).collect(),
            Style::Runs => (0..n as i32).map(|i| 4 - (i % 8 - 4).abs()).collect(),
            Style::BrokenChords => (0..n as i32).map(|i| 3 - (i % 6 - 3).abs()).collect(),
            Style::Anchor => (0..n as i32)
                .map(|i| if i % 2 == 0 { 0 } else { 2 + (i / 2) % 3 })
                .collect(),
        };
        while c.len() < n {
            let last = *c.last().unwrap_or(&0);
            c.push(last + if c.len() % 2 == 1 { 1 } else { -1 });
        }
        c.truncate(n);
        c
    }

    /// One bar of the tune for fighter `k`: bar `pos` of a phrase `bars` long, at busyness `level`.
    fn tune_bar(&mut self, k: usize, bar: i64, pos: usize, bars: usize, level: usize, hits: bool) -> Vec<Note> {
        let (b, sheet) = (self.b, self.b.sheets[k].expect("a written fighter"));
        let (opening, closing) = (pos == 0, pos + 1 == bars);
        let cell = self.rhythm(k, bar, level, closing, hits);
        let n = cell.len();
        let (lo, hi) = sheet.tune;
        let sc = self.scale(bar, lo, hi);
        let ch = self.tones(bar, lo, hi);
        let rnd = |salt: u64| draw(b.seed, k, bar, salt);
        let mut ps: Vec<i32> = if opening || !closing {
            if opening {
                self.phrases[k] += 1;
            }
            let pool = if b.lean == Style::BrokenChords { &ch } else { &sc };
            let from = if opening {
                let lift = [-2, 0, 2][(rnd(2) * 3.0) as usize % 3];
                let start = nearest(&ch, sheet.centre - 3 + lift, &[self.cur[k]]).unwrap_or(sheet.centre);
                step(pool, start, [0, 0, 1, 2][(rnd(3) * 4.0) as usize % 4])
            } else {
                step(pool, self.cur[k], if rnd(2) < 0.5 { -1 } else { 1 })
            };
            self.contour(k, bar, n).iter().map(|c| step(pool, from, *c)).collect()
        } else {
            Vec::new()
        };
        if closing && !opening {
            // the answer: by step toward a chord note, which it lands on and holds
            let cur = self.cur[k];
            let away = [-5, -3, 3, 4][(rnd(4) * 4.0) as usize % 4];
            let goal = nearest(&ch, cur + away, &[cur]).unwrap_or(cur);
            let mut m = cur;
            for i in 0..n {
                let left = (n - 1 - i) as i32;
                m = if left <= 4 {
                    step(&sc, goal, if m > goal { left } else { -left })
                } else {
                    step(&sc, m, if m > goal { -1 } else { 1 })
                };
                ps.push(m);
            }
            ps[n - 1] = goal;
        } else if closing {
            // a one-bar phrase closes itself
            ps[n - 1] = nearest(&ch, ps[n - 1], &[]).unwrap_or(ps[n - 1]);
        }
        // leaps fold back, awkward intervals step aside, beats one and three take chord notes
        for i in 0..n {
            if cell[i] == 0 || cell[i] == 8 {
                ps[i] = nearest(&ch, ps[i], &[]).unwrap_or(ps[i]);
            }
            if i == 0 {
                continue;
            }
            let prev = ps[i - 1];
            while ps[i] - prev > 8 && ps[i] - 12 >= lo {
                ps[i] -= 12;
            }
            while prev - ps[i] > 8 && ps[i] + 12 <= hi {
                ps[i] += 12;
            }
            if matches!((ps[i] - prev).abs(), 6 | 10 | 11) {
                ps[i] = step(&sc, ps[i], if ps[i] < prev { 1 } else { -1 });
            }
            if ps[i] == prev {
                let toward = if i + 1 < n && ps[i + 1] < prev { -1 } else { 1 };
                let moved = step(&sc, prev, toward);
                ps[i] = if moved == prev { step(&sc, prev, -toward) } else { moved };
            }
        }
        if closing && n >= 1 {
            // the phrase ends on a chord note, whatever the smoothing did; the note before gives way to it
            let before = if n >= 2 { vec![ps[n - 2]] } else { vec![self.cur[k]] };
            ps[n - 1] = nearest(&ch, ps[n - 1], &before).unwrap_or(ps[n - 1]);
        }
        let b16 = bar * 16;
        let mut out = Vec::with_capacity(n + 4);
        for i in 0..n {
            let slot = i64::from(cell[i]);
            let len = match cell.get(i + 1) {
                Some(next) => (i64::from(*next) - slot).min(6),
                None if closing => (14 - slot).clamp(1, 8),
                None => (16 - slot).min(4),
            };
            let (mut m, mut len) = (ps[i].clamp(lo, hi), len);
            // clear of a fighter the composer does not write
            if self.clashes(k, b16 + slot, len, m) {
                let around = [
                    ps.get(i.wrapping_sub(1)).copied().unwrap_or(-1),
                    ps.get(i + 1).copied().unwrap_or(-1),
                ];
                match self.clear(k, b16 + slot, len, m, &[&ch, &sc], &around) {
                    Some(found) => (m, len) = found,
                    None => continue,
                }
            }
            out.push(self.note(k, b16 + slot, len, m, Kind::Tune));
        }
        // ornaments, where the style has them and the ramp has reached them
        let ramp = b.plan.ramp((b16 + 8) as f64);
        let quick = sheet.fastest <= b.map.s16;
        if b.guide.turns && level == 2 && quick && rnd(5) < 0.5 {
            // a turn on the first long note that no hit lands on: the note, the step above, the note, the step below
            if let Some(i) = out.iter().position(|x| x.len >= 6 && x.hit.is_none()) {
                let x = out[i].clone();
                let (up, down) = (step(&sc, x.midi, 1), step(&sc, x.midi, -1));
                if up != x.midi && down != x.midi {
                    let turn = [(0, x.midi), (1, up), (2, x.midi), (3, down)];
                    let mut notes: Vec<Note> = turn
                        .iter()
                        .map(|(d, m)| self.note(k, x.s + d, 1, *m, Kind::Tune))
                        .collect();
                    notes.push(Note {
                        s: x.s + 4,
                        len: x.len - 4,
                        hit: None,
                        damage: 0.0,
                        ..x
                    });
                    out.splice(i..=i, notes);
                }
            }
        }
        if b.guide.grace && ramp >= 0.4 && rnd(6) < 0.2 + 0.4 * ramp {
            // a grace note into the first note of the bar that follows a rest (or opens the phrase)
            let after_rest = |i: usize| i == 0 || out[i - 1].s + out[i - 1].len < out[i].s;
            if let Some(i) =
                (0..out.len()).find(|&i| after_rest(i) && out[i].len >= 2 && out[i].hit != Some(Grade::Heavy))
            {
                let under = step(&sc, out[i].midi, -1);
                if under != out[i].midi {
                    out[i].grace = Some(under);
                }
            }
        }
        if let Some(last) = out.last() {
            self.cur[k] = last.midi;
        }
        out
    }

    /// The backing hits of fighter `k` (design `docs/studio/2026-12-04-backing-hits-design.md`): in the bars where it
    /// backs, its ordinary landed hits and its light moments, outside its own special moves and before the K.O., at
    /// most one in each span of its note limit (a hit over a light moment, the harder hit over the softer; none in a
    /// span where such a moment already starts a note of its own). Each one answers with a short chord note high in
    /// the backing range where the other fighter's tune starts no note within a sixteenth, else strikes the held
    /// note it lands in again; a drum adds a ghost stroke. A held note an answer lands in stops for it and comes back
    /// after it. Every added note carries its moment's time ([`Note::tap`]).
    fn backing_hits(&mut self, k: usize) {
        let (Some(span), Some(sheet)) = (self.b.backing[k], self.b.sheets[k]) else {
            return;
        };
        let (map, plan) = (self.b.map, self.b.plan);
        let span = i64::from(span.max(1));
        // the sixteenths of its own special moves, as the parts keep clear of them (`make_room`)
        let moves: Vec<(i64, i64)> = map.moves[k]
            .iter()
            .map(|m| (m.s16, ((m.t + m.secs) / map.s16).ceil() as i64))
            .collect();
        let in_move = |s: i64| moves.iter().any(|(a, z)| *a <= s && s < *z);
        let move_after = |s: i64| {
            moves
                .iter()
                .map(|(a, _)| *a)
                .filter(|a| *a > s)
                .min()
                .unwrap_or(i64::MAX)
        };
        let backs = |s: i64| {
            s >= map.fight16 && s < map.end16 && plan.tune(s.div_euclid(16) as usize) != Some(k) && !in_move(s)
        };
        // (sixteenth, time, weight): a landed hit weighs more than any light moment
        let mut moments: Vec<(i64, f64, f64)> = map.hits[k]
            .iter()
            .filter(|h| h.grade == Grade::Plain && !h.ko && !h.special && backs(h.s16) && !map.in_move(k, h.t))
            .map(|h| (h.s16, h.t, 2.0 + h.damage))
            .chain(
                map.lights[k]
                    .iter()
                    .filter(|m| backs(m.s16) && !map.in_move(k, m.t))
                    .map(|m| (m.s16, m.t, 1.0)),
            )
            .collect();
        moments.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut chosen: Vec<(i64, f64)> = Vec::new();
        let mut i = 0;
        while i < moments.len() {
            let group = moments[i].0.div_euclid(span);
            let mut j = i;
            while j < moments.len() && moments[j].0.div_euclid(span) == group {
                j += 1;
            }
            let heard = moments[i..j].iter().any(|m| self.parts[k].iter().any(|n| n.s == m.0));
            if !heard
                && let Some(best) = moments[i..j]
                    .iter()
                    .copied()
                    .reduce(|a, b| if b.2 > a.2 { b } else { a })
            {
                chosen.push((best.0, best.1));
            }
            i = j;
        }
        let (lo, hi) = sheet.back;
        let kit = sheet.kit();
        // a slow instrument plays no two notes a sixteenth apart
        let gap = if kit.is_none() && sheet.fastest > map.s16 { 2 } else { 1 };
        // a wind's or a bow's held note sounds an eighth before a backing hit cuts in
        let held_min = if sheet.breath.is_some() || sheet.bowed() {
            HELD
        } else {
            gap
        };
        let answers = kit.is_none() && !self.plays_bass(k) && sheet.backing != Backing::BassLine;
        let mut last_answer: Option<i32> = None;
        for (s, t) in chosen {
            let bar = s.div_euclid(16);
            let parts = &self.parts[k];
            let inside = parts.iter().position(|n| n.s < s && s < n.s + n.len);
            let at = parts.partition_point(|n| n.s < s);
            let next_start = parts.get(at).map_or(map.end16, |n| n.s).min(move_after(s));
            if let Some(kit) = kit {
                // a ghost stroke on the piece that keeps time; a stroke it lands in stops for it
                let end = inside.map_or(next_start, |i| parts[i].s + parts[i].len);
                if let Some(i) = inside {
                    self.parts[k][i].len = s - self.parts[k][i].s;
                }
                let mut n = self.note(
                    k,
                    s,
                    (end - s).clamp(1, 2),
                    self.piece(k, kit, bar, kit.tick),
                    Kind::Backing,
                );
                n.strength = Some(GHOST);
                n.tap = Some(Tap { t, restrike: false });
                self.parts[k].insert(at, n);
                continue;
            }
            let tune_busy = match self.b.sheets[1 - k] {
                Some(_) => self.parts[1 - k]
                    .iter()
                    .any(|n| n.kind == Kind::Tune && (n.s - s).abs() <= 1),
                // (a fighter the composer does not write: its line says nothing of where its notes start)
                None => true,
            };
            let mut answered = false;
            if answers && !tune_busy {
                let held = inside.map(|i| self.parts[k][i].clone());
                let room = match &held {
                    Some(h) if s - h.s >= held_min => (h.s + h.len - s).min(ANSWER),
                    Some(_) => 0,
                    None => (next_start - s).min(ANSWER),
                };
                let prev_start = at.checked_sub(1).map_or(i64::MIN / 2, |j| parts[j].s);
                let room = if s - prev_start < gap || room < gap { 0 } else { room };
                // a wind keeps a breath in the rest it answers in
                let prev_end = at.checked_sub(1).map_or(map.fight16, |j| parts[j].s + parts[j].len);
                let breathes =
                    held.is_some() || sheet.breath.is_none() || s - prev_end >= 2 || next_start - (s + room) >= 2;
                if room >= 1 && breathes {
                    let all = self.tones(bar, lo, hi);
                    let upper: Vec<i32> = all.iter().copied().filter(|m| *m >= (lo + hi) / 2).collect();
                    let pool: &[i32] = if upper.is_empty() { &all } else { &upper };
                    let want = match last_answer {
                        Some(m) => step(pool, m, if s.div_euclid(2) % 2 == 0 { 1 } else { -1 }),
                        None => nearest(pool, (lo + hi) / 2 + 3, &[]).unwrap_or(hi - 2),
                    };
                    let before = at.checked_sub(1).map(|j| parts[j].midi);
                    let after = parts.get(at).map(|n| n.midi);
                    let mut avoid: Vec<i32> = [before, after, last_answer].into_iter().flatten().collect();
                    if let Some(h) = &held {
                        avoid.push(h.midi);
                    }
                    if let Some((m, len)) = self.clear(k, s, room, want, &[pool, &all], &avoid)
                        && !avoid.contains(&m)
                        && len >= gap
                    {
                        let mut n = self.note(k, s, len, m, Kind::Backing);
                        n.tap = Some(Tap { t, restrike: false });
                        last_answer = Some(m);
                        answered = true;
                        let mut back_in = None;
                        if let (Some(i), Some(h)) = (inside, held) {
                            self.parts[k][i].len = s - h.s;
                            self.parts[k][i].last = false;
                            let rest = h.s + h.len - (s + len);
                            if rest >= RESUME {
                                back_in = Some(Note {
                                    s: s + len,
                                    len: rest,
                                    hit: None,
                                    damage: 0.0,
                                    first: false,
                                    peak: false,
                                    grace: None,
                                    tap: None,
                                    ..h
                                });
                            }
                        }
                        self.parts[k].insert(at, n);
                        if let Some(b) = back_in {
                            self.parts[k].insert(at + 1, b);
                        }
                    }
                }
            }
            if !answered
                && let Some(i) = inside
                && s - self.parts[k][i].s >= held_min
                && self.parts[k][i].s + self.parts[k][i].len - s >= gap
            {
                // strike the held note again
                let h = self.parts[k][i].clone();
                let mut again = Note {
                    s,
                    len: h.s + h.len - s,
                    first: false,
                    peak: false,
                    grace: None,
                    tap: Some(Tap { t, restrike: true }),
                    ..h
                };
                (again.hit, again.damage) = self.hit_on(k, s);
                self.parts[k][i].len = s - h.s;
                self.parts[k][i].last = false;
                self.parts[k].insert(at, again);
            } else if !answered && !answers && inside.is_none() {
                self.bass_onto(k, s, t, at, gap);
            }
        }
    }

    /// A bass line meets a backing hit a sixteenth from one of its notes off the beat: that note moves onto the
    /// moment (the note before giving way where it runs into it), where the move grinds against nothing.
    fn bass_onto(&mut self, k: usize, s: i64, t: f64, at: usize, gap: i64) {
        let part = &self.parts[k];
        let prev = at.checked_sub(1);
        // the note a sixteenth later comes forward
        if let Some(n) = part.get(at).filter(|n| n.s == s + 1 && n.s.rem_euclid(4) != 0)
            && prev.is_none_or(|j| s - part[j].s >= gap.max(2) && part[j].s + part[j].len <= s + 1)
            && !self.clashes(k, s, 1, n.midi)
        {
            let midi = n.midi;
            if let Some(j) = prev {
                let p = &mut self.parts[k][j];
                p.len = p.len.min(s - p.s);
            }
            let (hit, damage) = self.hit_on(k, s);
            let n = &mut self.parts[k][at];
            (n.s, n.len, n.hit, n.damage) = (s, n.len + 1, hit, damage);
            n.tap = Some(Tap { t, restrike: false });
            debug_assert_eq!(n.midi, midi);
            return;
        }
        // the note a sixteenth earlier comes later
        if let Some(j) = prev
            && part[j].s == s - 1
            && part[j].s.rem_euclid(4) != 0
            && part[j].len >= 2
            && part.get(at).is_none_or(|n| n.s - s >= gap)
        {
            let (hit, damage) = self.hit_on(k, s);
            let n = &mut self.parts[k][j];
            (n.s, n.len, n.hit, n.damage) = (s, n.len - 1, hit, damage);
            n.tap = Some(Tap { t, restrike: false });
        }
    }

    /// One bar of held backing notes for fighter `k`, under the tune already written for this bar.
    fn held_bar(&mut self, k: usize, bar: i64, level: usize, closing: bool) -> Vec<Note> {
        let sheet = self.b.sheets[k].expect("a written fighter");
        let (lo, hi) = sheet.back;
        let b16 = bar * 16;
        let all = self.tones(bar, lo, hi);
        // the chord's third and its last note (a seventh where it has one): the notes that say what the chord is
        let colour: Vec<i32> = match parse_chord(self.chord(bar)) {
            Ok(c) => {
                let pcs = c.pcs();
                let keep = [pcs[1.min(pcs.len() - 1)], pcs[pcs.len() - 1]];
                all.iter()
                    .copied()
                    .filter(|m| keep.contains(&m.rem_euclid(12)))
                    .collect()
            }
            Err(_) => Vec::new(),
        };
        let spans: &[(i64, i64)] = match (level, closing) {
            (0, _) => &[(0, 14)],
            (1, _) | (2, false) => &[(0, 8), (8, 6)],
            _ => &[(0, 8)],
        };
        let sc = self.scale(bar, lo, hi);
        let mut out = Vec::new();
        let mut last = self.last_back[k];
        for (i, &(slot, len)) in spans.iter().enumerate() {
            let pool = if i == 0 && !colour.is_empty() { &colour } else { &all };
            let target = last.unwrap_or((lo + hi) / 2);
            // under the tune where it can be, never grinding against it, never the note before
            let under = (b16 + slot..b16 + slot + len)
                .filter_map(|s| self.sounds(1 - k, s))
                .min()
                .unwrap_or(i32::MAX);
            let avoid: Vec<i32> = last.into_iter().collect();
            let choice = pool
                .iter()
                .chain(all.iter())
                .copied()
                .filter(|m| Some(*m) != last && !self.clashes(k, b16 + slot, len, *m))
                .min_by_key(|m| ((m - target).abs() + if *m >= under { 4 } else { 0 }, *m))
                .map(|m| (m, len))
                .or_else(|| self.clear(k, b16 + slot, len, target, &[&sc], &avoid));
            let Some((m, len)) = choice else { continue };
            out.push(self.note(k, b16 + slot, len, m, Kind::Backing));
            last = Some(m);
        }
        if level == 2 && closing {
            // a short answer in the tune's rest, in the upper part of the backing range
            if let Some(top) = nearest(&all, hi - 2, &last.into_iter().collect::<Vec<_>>()) {
                for (slot, m) in [(10, step(&sc, top, -1)), (12, top)] {
                    if Some(m) != last && !self.clashes(k, b16 + slot, 2, m) {
                        out.push(self.note(k, b16 + slot, 2, m, Kind::Backing));
                        last = Some(m);
                    }
                }
            }
        }
        self.last_back[k] = last;
        out
    }

    /// One bar of chords for fighter `k` in the guide's rhythm, `voices` notes each, under the tune already written
    /// for this bar. The top note is the chord note nearest the last chord's top (so the hand moves as little as it
    /// can), under the tune where it can be; the notes under it are the chord's nearest, each a third or more from
    /// the one above. No note of a chord grinds against the tune.
    fn chord_bar(&mut self, k: usize, bar: i64, level: usize, closing: bool, voices: usize) -> Vec<Note> {
        let sheet = self.b.sheets[k].expect("a written fighter");
        let (lo, hi) = sheet.back;
        let b16 = bar * 16;
        let all = self.tones(bar, lo, hi);
        let mut out = Vec::new();
        let mut last = self.last_back[k];
        for &(slot, len) in self.b.guide.comp[level] {
            let (slot, len) = (i64::from(slot), i64::from(len));
            // a phrase's last bar leaves its end to the tune's rest
            if closing && slot >= 12 {
                continue;
            }
            let free: Vec<i32> = all
                .iter()
                .copied()
                // (a chord is struck again and again: none of its notes may grind against the tune at all)
                .filter(|m| !(b16 + slot..b16 + slot + len).any(|s| self.grinds_on(1 - k, s, *m)))
                .collect();
            let target = last.unwrap_or(hi - 2);
            let under = (b16 + slot..b16 + slot + len)
                .filter_map(|s| self.sounds(1 - k, s))
                .min()
                .unwrap_or(i32::MAX);
            // the chord under a top note: the chord's notes down from it, a minor third apart at least
            let below = |top: i32| -> Vec<i32> {
                let mut with = Vec::new();
                let mut above = top;
                for m in free.iter().rev().copied().filter(|m| *m < top) {
                    if with.len() + 1 >= voices {
                        break;
                    }
                    if above - m >= 3 {
                        with.push(m);
                        above = m;
                    }
                }
                with.reverse();
                with
            };
            // the top note nearest the last chord's that leaves room for a whole chord, under the tune where it can
            let Some(top) = free.iter().copied().min_by_key(|m| {
                let n = below(*m).len() as i32 + 1;
                let short = 6 * (3.min(voices as i32) - n).max(0) + (voices as i32 - n).max(0);
                (short + (m - target).abs() + if *m >= under { 4 } else { 0 }, *m)
            }) else {
                continue;
            };
            let with = below(top);
            let mut n = self.note(k, b16 + slot, len, top, Kind::Chord);
            n.with = with;
            out.push(n);
            last = Some(top);
        }
        self.last_back[k] = last;
        out
    }

    /// Under each tune note of a fighter whose sheet rolls chords: the chord notes a rolled chord may add, up to
    /// `most` of them, the nearest under the note first, each a third or more from the one above and none grinding
    /// against the other part.
    fn under_tune(&mut self, k: usize) {
        let Some(sheet) = self.b.sheets[k] else { return };
        let rolls = sheet.uses().any(|(_, u)| u.way == Way::Roll) || sheet.heavy_hit.contains(&Way::Roll);
        if !rolls {
            return;
        }
        let most = match sheet.backing {
            Backing::Chords { voices, .. } => usize::from(voices).saturating_sub(1).max(1),
            _ => 2,
        };
        let lo = sheet.back.0.min(sheet.tune.0);
        for i in 0..self.parts[k].len() {
            let n = self.parts[k][i].clone();
            if n.kind != Kind::Tune {
                continue;
            }
            // (the chord's own notes only: where the range holds none there is nothing to roll)
            let tones = self
                .b
                .harmony
                .chord_tones(lo.max(n.midi - 16), n.midi - 3, self.chord(n.s.div_euclid(16)))
                .unwrap_or_default();
            let mut with = Vec::new();
            let mut above = n.midi;
            for m in tones.into_iter().rev() {
                if with.len() >= most {
                    break;
                }
                if above - m >= 3 && !(n.s..n.s + n.len.min(2)).any(|s| self.grinds_on(1 - k, s, m)) {
                    with.push(m);
                    above = m;
                }
            }
            with.reverse();
            self.parts[k][i].with = with;
        }
    }

    /// One bar of the guide's bass line for fighter `k`.
    fn bass_bar(&mut self, k: usize, bar: i64, level: usize) -> Vec<Note> {
        let sheet = self.b.sheets[k].expect("a written fighter");
        let (lo, hi) = sheet.back;
        let b16 = bar * 16;
        let sc = self.scale(bar, lo, hi);
        let root_of = |w: &Writer, bar: i64, near: i32| -> Option<(i32, Vec<i32>)> {
            let c = parse_chord(w.chord(bar)).ok()?;
            let roots: Vec<i32> = (lo..=hi).filter(|m| m.rem_euclid(12) == c.root).collect();
            Some((nearest(&roots, near, &[])?, c.intervals.to_vec()))
        };
        // the root in the lower half of the range, where a bass line sits
        let Some((root, iv)) = root_of(self, bar, lo + 4) else {
            return Vec::new();
        };
        let fit = |m: i32| if m > hi && m - 12 >= lo { m - 12 } else { m };
        let (third, fifth) = (fit(root + iv[1.min(iv.len() - 1)]), fit(root + iv[2.min(iv.len() - 1)]));
        let next_root = root_of(self, bar + 1, root).map_or(root, |(r, _)| r);
        // (a wind breathes before the bar line: it leaves a pattern's pickup into the next bar out)
        let pattern: Vec<(u8, BassStep)> = self.b.guide.bass[level]
            .iter()
            .copied()
            .filter(|(slot, _)| sheet.breath.is_none() || *slot < 14)
            .collect();
        let mut out: Vec<Note> = Vec::new();
        let mut prev = self.last_back[k];
        for (i, &(slot, what)) in pattern.iter().enumerate() {
            let slot = i64::from(slot);
            let end = pattern.get(i + 1).map_or(16, |(s, _)| i64::from(*s));
            let gap = end - slot;
            // a breath before the bar line, a hair of air between the notes of a walking line
            let len = if end == 16 {
                gap - 2
            } else if gap >= 4 {
                gap - 1
            } else {
                gap
            };
            let from = prev.unwrap_or(root);
            let mut m = match what {
                BassStep::Root => root,
                BassStep::Third => third,
                BassStep::Fifth => fifth,
                BassStep::Octave => {
                    if root + 12 <= hi {
                        root + 12
                    } else {
                        fifth
                    }
                }
                BassStep::Walk => step(&sc, from, if next_root >= from { 1 } else { -1 }),
                BassStep::Approach => {
                    let under = next_root - 1;
                    if under >= lo && Some(under) != prev {
                        under
                    } else {
                        next_root + 1
                    }
                }
            };
            if Some(m) == prev {
                // never the note before: the fifth, else the third, else the next scale step
                m = [fifth, third, step(&sc, m, 1), step(&sc, m, -1)]
                    .into_iter()
                    .find(|x| Some(*x) != prev)
                    .unwrap_or(m);
            }
            let (mut m, mut len) = (m.clamp(lo, hi), len);
            if self.clashes(k, b16 + slot, len, m) {
                let avoid: Vec<i32> = prev.into_iter().collect();
                match self.clear(k, b16 + slot, len, m, &[&[root, fifth, third], &sc], &avoid) {
                    Some(found) => (m, len) = found,
                    None => continue,
                }
            }
            out.push(self.note(k, b16 + slot, len, m, Kind::Bass));
            prev = Some(m);
        }
        self.last_back[k] = prev;
        out
    }

    /// Whether fighter `k`'s backing part is a bass line.
    fn plays_bass(&self, k: usize) -> bool {
        self.kit(k).is_none()
            && (self.b.bass == Some(k) || self.b.sheets[k].is_some_and(|s| s.backing == Backing::BassLine))
    }

    /// One bar of fighter `k`'s own turn: its tune, or a drum's phrase.
    fn turn_bar(&mut self, k: usize, bar: i64, pos: usize, bars: usize, level: usize, hits: bool) -> Vec<Note> {
        match self.kit(k) {
            Some(kit) => self.drum_bar(k, kit, bar, pos, bars, level, hits),
            None => self.tune_bar(k, bar, pos, bars, level, hits),
        }
    }

    fn write(&mut self) {
        let plan = self.b.plan;
        for bar in plan.fight_bar..=plan.end_bar {
            let Some(ph) = plan.phrase_at(bar).copied() else {
                continue;
            };
            let (pos, bar) = (bar - ph.bar, bar as i64);
            // a phrase longer than two bars is a question and an answer: each half opens and closes, so a tune
            // rests (and a wind breathes) every other bar whoever holds it
            let half = pos / 2 * 2;
            let (pos, bars) = (pos - half, 2.min(ph.bars - half));
            let level = plan.level((bar * 16 + 8) as f64);
            // each fighter at the plan's busyness, moved by its own tuning
            let busy = self.b.busy;
            let level = |k: usize| (level as i32 + busy[k]).clamp(0, 2) as usize;
            let closing = pos + 1 == bars;
            // the tune first, so the backing part knows what it sits under
            if self.b.sheets[ph.tune].is_some() {
                let notes = self.turn_bar(ph.tune, bar, pos, bars, level(ph.tune), true);
                self.parts[ph.tune].extend(notes);
            }
            let other = 1 - ph.tune;
            if self.b.sheets[other].is_some() {
                let notes = match self.b.sheets[other].map(|s| s.backing) {
                    Some(Backing::Groove(kit)) => self.groove_bar(other, kit, bar, level(other), closing),
                    _ if self.plays_bass(other) => self.bass_bar(other, bar, level(other)),
                    Some(Backing::Arp) => self.arp_bar(other, bar, level(other), closing),
                    Some(Backing::Chords { voices, .. }) => {
                        self.chord_bar(other, bar, level(other), closing, usize::from(voices))
                    }
                    _ => self.held_bar(other, bar, level(other), closing),
                };
                self.parts[other].extend(notes);
            }
        }
    }

    /// A fighter's own special-move sounds and the K.O. take their room out of its part.
    fn make_room(&mut self, k: usize) {
        let map = self.b.map;
        let spans: Vec<(i64, i64)> = map.moves[k]
            .iter()
            .map(|m| (m.s16, ((m.t + m.secs) / map.s16).ceil() as i64))
            .collect();
        let end = map.end16;
        // (a drum's stroke is a moment: it is not moved to after the move)
        let drum = self.kit(k).is_some();
        let notes = std::mem::take(&mut self.parts[k]);
        self.parts[k] = notes
            .into_iter()
            .filter_map(|mut n| {
                if let Some((_, z)) = spans.iter().find(|(a, z)| *a <= n.s && n.s < *z) {
                    // a held note comes in when the move is over, if enough of it is left; a tune note is gone
                    let rest = n.s + n.len - z;
                    if n.kind == Kind::Tune || drum || rest < 2 || spans.iter().any(|(a, b)| a <= z && z < b) {
                        return None;
                    }
                    n.s = *z;
                    n.len = rest;
                    (n.hit, n.damage) = self.hit_on(k, n.s);
                }
                if n.s >= end {
                    return None;
                }
                let stop = spans
                    .iter()
                    .map(|(a, _)| *a)
                    .filter(|a| *a > n.s)
                    .min()
                    .unwrap_or(i64::MAX)
                    .min(end);
                n.len = n.len.min(stop - n.s);
                (n.len >= 1).then_some(n)
            })
            .collect();
    }

    /// No note twice in a row: the later one moves a step toward what follows, clear of the other part.
    fn no_repeats(&mut self, k: usize) {
        let Some(sheet) = self.b.sheets[k] else { return };
        // (a drum's strokes are the same drum again and again)
        if sheet.kit().is_some() {
            return;
        }
        for i in 1..self.parts[k].len() {
            // a chord may come again: its rhythm is what it plays
            if self.parts[k][i].midi != self.parts[k][i - 1].midi || self.parts[k][i].kind == Kind::Chord {
                continue;
            }
            // a phrase's last note keeps its chord note: the note before it gives way instead
            let i = if self.parts[k][i].last && self.parts[k][i - 1].kind == Kind::Tune && !self.parts[k][i - 1].last {
                i - 1
            } else {
                i
            };
            let cur = self.parts[k][i].clone();
            let prev = if i > 0 { self.parts[k][i - 1].midi } else { -1 };
            let next = self.parts[k].get(i + 1).map_or(cur.midi + 1, |n| n.midi);
            let (lo, hi) = if cur.kind == Kind::Tune { sheet.tune } else { sheet.back };
            let bar = cur.s.div_euclid(16);
            let pool = if cur.kind == Kind::Tune && cur.s.rem_euclid(8) != 0 && !cur.last {
                self.scale(bar, lo, hi)
            } else {
                self.tones(bar, lo, hi)
            };
            let want = cur.midi + if next >= cur.midi { 2 } else { -2 };
            let free: Vec<i32> = pool
                .iter()
                .copied()
                .filter(|m| *m != prev && *m != next && !self.clashes(k, cur.s, cur.len, *m))
                .collect();
            let wide = if cur.last {
                self.tones(bar, lo, hi)
            } else {
                self.scale(bar, lo, hi)
            };
            match self.clear(k, cur.s, cur.len, want, &[&free, &wide], &[prev, next]) {
                Some((m, len)) => {
                    self.parts[k][i].midi = m;
                    self.parts[k][i].len = len;
                }
                // nowhere to go: the repeat is left out
                None => self.parts[k][i].len = 0,
            }
        }
    }

    /// A phrase's last note lands on a chord note, also where a special move or the K.O. cut the phrase short.
    fn land(&mut self, k: usize, i: usize) {
        let Some(sheet) = self.b.sheets[k] else { return };
        if sheet.kit().is_some() {
            return;
        }
        let n = self.parts[k][i].clone();
        let ch = self.tones(n.s.div_euclid(16), sheet.tune.0, sheet.tune.1);
        if ch.contains(&n.midi) {
            return;
        }
        let before = if i > 0 { self.parts[k][i - 1].midi } else { -1 };
        if let Some((m, len)) = self.clear(k, n.s, n.len, n.midi, &[&ch], &[before]) {
            self.parts[k][i].midi = m;
            self.parts[k][i].len = len;
        }
    }

    /// The first, the last and the top tune note of each of fighter `k`'s phrases.
    fn mark_phrases(&mut self, k: usize) {
        for ph in &self.b.plan.phrases {
            if ph.tune != k {
                continue;
            }
            let (a, z) = (ph.bar as i64 * 16, (ph.bar + ph.bars) as i64 * 16);
            let ix: Vec<usize> = (0..self.parts[k].len())
                .filter(|&i| {
                    let n = &self.parts[k][i];
                    n.kind == Kind::Tune && a <= n.s && n.s < z
                })
                .collect();
            let (Some(&first), Some(&last)) = (ix.first(), ix.last()) else {
                continue;
            };
            self.parts[k][first].first = true;
            self.parts[k][last].last = true;
            self.land(k, last);
            if ix.len() >= 3 {
                let notes = &self.parts[k];
                let top = ix.iter().copied().filter(|&i| notes[i].len >= 2).max_by(|&x, &y| {
                    notes[x]
                        .midi
                        .cmp(&notes[y].midi)
                        .then(notes[x].hit.cmp(&notes[y].hit))
                        .then(y.cmp(&x))
                });
                if let Some(top) = top {
                    self.parts[k][top].peak = true;
                }
            }
        }
    }
}

/// Both fighters' parts from FIGHT! to the K.O., in time order; empty for a fighter without an idiom sheet.
pub fn write_parts(b: &Brief) -> [Vec<Note>; 2] {
    let mut w = Writer::new(b);
    w.write();
    for k in 0..2 {
        w.make_room(k);
    }
    for k in 0..2 {
        w.mark_phrases(k);
        w.no_repeats(k);
        w.parts[k].retain(|n| n.len >= 1);
    }
    for k in 0..2 {
        w.backing_hits(k);
    }
    for k in 0..2 {
        w.under_tune(k);
    }
    w.parts
}

/// A victory solo for fighter `k`: `bars` bars of tune from sixteenth `from16`, at the busiest level, in phrases as
/// the guide has them, the last bar closing.
pub fn write_solo(b: &Brief, k: usize, from16: i64, bars: usize) -> Vec<Note> {
    if b.sheets[k].is_none() || bars == 0 {
        return Vec::new();
    }
    let mut w = Writer::new(b);
    let first = from16.div_euclid(16);
    let per = b.guide.phrase_bars.clamp(1, 2);
    for i in 0..bars {
        // the last phrase takes what is left, so the solo's last bar is always a closing one
        let start = i / per * per;
        let len = per.min(bars - start);
        let notes = w.turn_bar(k, first + i as i64, i - start, len, 2, false);
        w.parts[k].extend(notes);
    }
    if let Some(n) = w.parts[k].first_mut() {
        n.first = true;
    }
    if let Some(n) = w.parts[k].last_mut() {
        n.last = true;
    }
    if let Some(i) = w.parts[k].len().checked_sub(1) {
        w.land(k, i);
    }
    w.no_repeats(k);
    w.parts[k].retain(|n| n.len >= 1);
    w.under_tune(k);
    std::mem::take(&mut w.parts[k])
}

#[cfg(test)]
pub(crate) mod tests {
    use bf_core::event::{Event, Value};
    use bf_core::grid::Grid;
    use bf_core::harmony::{chords_for, scale};

    use super::super::guide::{ALL, GENERAL, JAZZ, LATIN};
    use super::super::idiom::sheet;
    use super::*;
    use crate::personality::personality;

    /// A made-up fight: fighter 0 lands about three hits a bar, fighter 1 half as many, a few of each hard, each
    /// with a special move now and then, to a K.O. inside bar `end_bar`.
    pub(crate) fn fight(names: [&str; 2], end_bar: usize, seed: u64) -> (Grid, Harmony, FightMap) {
        let grid = Grid::new(140.0);
        let loop_: Vec<String> = ["Dm", "Dm", "Gm", "Gm", "Bb7", "A7", "Dm", "A7"]
            .map(String::from)
            .to_vec();
        let chords = chords_for(&["Dm".into(), "A7".into()], &loop_, &[], grid.n_bars);
        let h = Harmony::new(&grid, "D", scale("harmonic minor").unwrap(), chords, Some(loop_), 2).unwrap();
        let t_ko = (end_bar as f64 + 0.55) * grid.bar;
        let reads = names.map(|n| sheet(n).map_or(Reads::ANY, |s| s.reads));
        let mut events = Vec::new();
        let kinds = names.map(|n| sheet(n).map_or("hit", |s| s.reads.plain_hits[0]));
        let lights = names.map(|n| sheet(n).and_then(|s| s.reads.lights.first().copied()));
        let moves = names.map(|n| sheet(n).map(|s| s.reads.moves[0].0));
        let mut i = 0u64;
        let mut t = grid.t_fight + 0.03;
        while t < t_ko - 0.05 {
            i += 1;
            let r = |salt: u64| draw(seed, 7, i as i64, salt);
            let k = usize::from(r(1) < 0.33);
            if r(2) < 0.7 {
                let hard = r(3) < 0.08;
                let damage = if hard {
                    2.0 + r(4)
                } else if r(5) < 0.2 {
                    1.3
                } else {
                    1.0
                };
                events.push(Event {
                    t,
                    kind: "hit".into(),
                    fields: vec![
                        Value::Int(k as i64),
                        Value::Int(1 - k as i64),
                        Value::Float(damage),
                        Value::Float(0.0),
                        Value::Float(0.0),
                        Value::Str(kinds[k].into()),
                        Value::Int(0),
                    ],
                });
            } else if let Some(kind) = lights[k] {
                events.push(Event {
                    t,
                    kind: kind.into(),
                    fields: vec![Value::Int(k as i64), Value::Float(0.0)],
                });
            }
            if r(6) < 0.02
                && let Some(name) = moves[k]
            {
                events.push(Event {
                    t,
                    kind: "ability".into(),
                    fields: vec![
                        Value::Int(k as i64),
                        Value::Str(name.into()),
                        Value::Str("x".into()),
                        Value::Int(0),
                    ],
                });
            }
            t += grid.s16 * (1.0 + (r(7) * 5.0).floor());
        }
        events.push(Event {
            t: t_ko,
            kind: "hit".into(),
            fields: vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(1.0),
                Value::Float(0.0),
                Value::Float(0.0),
                Value::Str(kinds[0].into()),
                Value::Int(0),
            ],
        });
        let map = FightMap::of_events(&events, grid.s16, grid.t_fight, t_ko, 0, [&reads[0], &reads[1]]);
        (grid, h, map)
    }

    use super::super::fight_map::Reads;

    pub(crate) struct Case {
        pub harmony: Harmony,
        pub map: FightMap,
        pub plan: SongPlan,
        pub names: [&'static str; 2],
        pub grid: Grid,
    }

    pub(crate) fn case(names: [&'static str; 2], end_bar: usize, seed: u64, guide: &Guide) -> Case {
        let (grid, mut harmony, map) = fight(names, end_bar, seed);
        let both = names.iter().all(|n| sheet(n).is_some());
        let plan = SongPlan::new(&map, &harmony, guide, map.first().unwrap_or(0), both);
        if let Some(m) = &plan.middle {
            harmony.set_chords(m.bar, &m.chords).unwrap();
        }
        Case {
            harmony,
            map,
            plan,
            names,
            grid,
        }
    }

    impl Case {
        pub(crate) fn brief<'a>(&'a self, guide: &'a Guide, seed: u64, lines: [Option<Line<'a>>; 2]) -> Brief<'a> {
            Brief {
                map: &self.map,
                plan: &self.plan,
                harmony: &self.harmony,
                guide,
                sheets: self.names.map(sheet),
                people: self.names.map(personality),
                lines,
                bass: self.names.iter().position(|n| *n == "TUBA"),
                lean: Style::Signature,
                seed,
                busy: [0; 2],
                backing: [Some(bf_core::fightfile::HIT_LIMIT); 2],
            }
        }
    }

    fn name(m: i32) -> String {
        const N: [&str; 12] = ["C", "C#", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];
        format!("{}{}", N[m.rem_euclid(12) as usize], m / 12 - 1)
    }

    /// The parts as text, a bar a line: for reading a failure.
    pub(crate) fn show(c: &Case, parts: &[Vec<Note>; 2]) -> String {
        let mut out = String::new();
        for bar in c.plan.fight_bar..=c.plan.end_bar {
            out += &format!(
                "{bar:2} {:4} L{} ",
                c.harmony.chords[bar],
                c.plan.level((bar * 16 + 8) as f64)
            );
            for (k, part) in parts.iter().enumerate() {
                let who = if c.plan.tune(bar) == Some(k) { "tune" } else { "back" };
                out += &format!("| {who} ");
                for n in part.iter().filter(|n| n.s.div_euclid(16) == bar as i64) {
                    let mark = match n.hit {
                        Some(Grade::Heavy) => "!",
                        Some(Grade::Strong) => "*",
                        Some(Grade::Plain) => ".",
                        None => "",
                    };
                    out += &format!(
                        "{}:{}{}{} ",
                        n.s.rem_euclid(16),
                        name(n.midi),
                        mark,
                        if n.peak { "^" } else { "" }
                    );
                }
            }
            out += "\n";
        }
        out
    }

    /// Every note a written note holds for its length: itself, and a chord's other notes.
    fn sounded(n: &Note) -> Vec<i32> {
        let mut all = vec![n.midi];
        if n.kind == Kind::Chord {
            all.extend(&n.with);
        }
        all
    }

    /// The checks every written pair of parts must pass.
    pub(crate) fn check(c: &Case, parts: &[Vec<Note>; 2], lines: &[Option<Line>; 2]) {
        let text = show(c, parts);
        for k in 0..2 {
            let Some(sheet) = sheet(c.names[k]) else {
                assert!(parts[k].is_empty());
                continue;
            };
            let part = &parts[k];
            if let Some(kit) = sheet.kit() {
                check_kit(c, k, kit, part, &text);
                continue;
            }
            for w in part.windows(2) {
                // (a chord may come again: that is its rhythm; a backing hit may strike the held note again)
                assert!(
                    w[0].midi != w[1].midi
                        || w[0].kind == Kind::Chord
                        || w[1].kind == Kind::Chord
                        || w[1].tap.is_some_and(|t| t.restrike),
                    "{} repeats a note at {}\n{text}",
                    c.names[k],
                    w[1].s
                );
                assert!(
                    w[0].s + w[0].len <= w[1].s,
                    "{} overlaps at {}\n{text}",
                    c.names[k],
                    w[1].s
                );
            }
            for n in part {
                if n.last {
                    let chord = parse_chord(&c.harmony.chords[n.s.div_euclid(16) as usize])
                        .unwrap()
                        .pcs();
                    assert!(
                        chord.contains(&n.midi.rem_euclid(12)),
                        "{} ends a phrase off the chord at {}\n{text}",
                        c.names[k],
                        n.s
                    );
                }
                let (lo, hi) = if n.kind == Kind::Tune { sheet.tune } else { sheet.back };
                assert!(
                    (lo..=hi).contains(&n.midi),
                    "{} {} out of range at {}\n{text}",
                    c.names[k],
                    n.midi,
                    n.s
                );
                // a chord's other notes (and the notes a roll may add under a tune note): low to high under the
                // note, a minor third apart at least, on the bar's chord and in the instrument's range
                let floor = if n.kind == Kind::Chord {
                    lo
                } else {
                    sheet.back.0.min(lo)
                };
                let chord = parse_chord(&c.harmony.chords[n.s.div_euclid(16) as usize])
                    .unwrap()
                    .pcs();
                let mut under = n.with.clone();
                under.push(n.midi);
                assert!(
                    under.windows(2).all(|w| w[1] - w[0] >= 3) && under[0] >= floor,
                    "{} chord {under:?} at {}\n{text}",
                    c.names[k],
                    n.s
                );
                assert!(
                    n.with.iter().all(|m| chord.contains(&m.rem_euclid(12))),
                    "{} chord {under:?} off the harmony at {}\n{text}",
                    c.names[k],
                    n.s
                );
                assert!(n.with.is_empty() || n.kind != Kind::Bass);
                assert!(n.len >= 1 && n.s >= c.map.fight16 && n.s + n.len <= c.map.end16);
                // nothing while its own special-move sound plays
                let t = n.s as f64 * c.map.s16;
                assert!(
                    !c.map.in_move(k, t),
                    "{} plays into its own move at {}\n{text}",
                    c.names[k],
                    n.s
                );
                // clear of the other fighter
                let other = |s: i64| -> Vec<i32> {
                    match sheet_of(c, 1 - k) {
                        // (a drum has no notes to clash with)
                        true if kit_of(c, 1 - k) => Vec::new(),
                        true => parts[1 - k]
                            .iter()
                            .find(|o| o.s <= s && s < o.s + o.len)
                            .map(sounded)
                            .unwrap_or_default(),
                        false => lines[1 - k].and_then(|l| l(s)).into_iter().collect(),
                    }
                };
                let mine = sounded(n);
                let ground = (n.s..n.s + n.len)
                    .filter(|s| other(*s).iter().any(|o| mine.iter().any(|m| grinds(*m, *o))))
                    .count();
                assert!(
                    ground <= 1,
                    "{} grinds at {} for {ground} sixteenths\n{text}",
                    c.names[k],
                    n.s
                );
            }
            // a wind breathes: a rest of an eighth at least every `breath` bars
            if let Some(breath) = sheet.breath {
                let mut since = c.map.fight16;
                for w in part.windows(2) {
                    let (end, next) = (w[0].s + w[0].len, w[1].s);
                    if next - end >= 2 {
                        since = next;
                    }
                    let held = (w[1].s + w[1].len - since) as f64 / 16.0;
                    assert!(
                        held <= breath + 0.51,
                        "{} plays {held} bars without a breath to {}\n{text}",
                        c.names[k],
                        w[1].s
                    );
                }
            }
        }
    }

    fn sheet_of(c: &Case, k: usize) -> bool {
        sheet(c.names[k]).is_some()
    }

    fn kit_of(c: &Case, k: usize) -> bool {
        sheet(c.names[k]).is_some_and(|s| s.kit().is_some())
    }

    /// The checks a drum's written part must pass: strokes one at a time, each with its own strength, on the kit's
    /// own pieces (a tuned drum on the bar's chord root), none into its own special-move sound.
    fn check_kit(c: &Case, k: usize, kit: &Kit, part: &[Note], text: &str) {
        let sheet = sheet(c.names[k]).unwrap();
        for w in part.windows(2) {
            assert!(
                w[0].s + w[0].len <= w[1].s,
                "{} overlaps at {}\n{text}",
                c.names[k],
                w[1].s
            );
        }
        let mut pieces: Vec<i32> = kit.grooves.iter().flat_map(|g| g.iter().map(|x| x.1)).collect();
        pieces.extend([kit.down, kit.back, kit.tick]);
        pieces.extend(kit.fills);
        pieces.extend(kit.heavy);
        for n in part {
            assert!(n.kind == Kind::Tune || n.kind == Kind::Backing);
            assert!(n.with.is_empty());
            assert!(
                n.strength.is_some_and(|v| v > 0.0 && v <= 1.0),
                "{} at {}",
                c.names[k],
                n.s
            );
            assert!(n.len >= 1 && n.s >= c.map.fight16 && n.s + n.len <= c.map.end16);
            assert!(
                !c.map.in_move(k, n.s as f64 * c.map.s16),
                "{} plays into its own move at {}\n{text}",
                c.names[k],
                n.s
            );
            if kit.tuned {
                let root = parse_chord(&c.harmony.chords[n.s.div_euclid(16) as usize])
                    .unwrap()
                    .root;
                assert_eq!(n.midi.rem_euclid(12), root, "{} at {}\n{text}", c.names[k], n.s);
                assert!((sheet.back.0..sheet.back.0 + 12).contains(&n.midi));
            } else {
                assert!(
                    pieces.contains(&n.midi),
                    "{} strikes {} at {}\n{text}",
                    c.names[k],
                    n.midi,
                    n.s
                );
            }
            // a tune stroke on a beat is the kit's beat piece, and the beats are struck hardest
            if n.kind == Kind::Tune && n.s.rem_euclid(4) == 0 && !kit.tuned {
                let want = if n.s.rem_euclid(8) == 0 { kit.down } else { kit.back };
                assert_eq!(n.midi, want, "{} at {}\n{text}", c.names[k], n.s);
            }
        }
    }

    /// The share of fighter `k`'s hits in its own tune bars that land on the start of one of its notes.
    pub(crate) fn hits_met(c: &Case, parts: &[Vec<Note>; 2], k: usize) -> f64 {
        let (mut met, mut all) = (0, 0);
        for h in &c.map.hits[k] {
            let bar = h.s16.div_euclid(16) as usize;
            if c.plan.tune(bar) != Some(k) || c.map.in_move(k, h.s16 as f64 * c.map.s16) || h.s16 >= c.map.end16 {
                continue;
            }
            all += 1;
            met += usize::from(parts[k].iter().any(|n| n.s == h.s16));
        }
        met as f64 / all.max(1) as f64
    }

    /// Tune notes a bar over the tune bars of the first quarter of the fight and of the last.
    pub(crate) fn busyness(c: &Case, parts: &[Vec<Note>; 2]) -> (f64, f64) {
        let span = c.plan.end_bar - c.plan.fight_bar + 1;
        let per_bar = |a: usize, z: usize| {
            let n = parts
                .iter()
                .flatten()
                .filter(|n| n.kind == Kind::Tune && (a..z).contains(&(n.s.div_euclid(16) as usize)))
                .count();
            n as f64 / (z - a).max(1) as f64
        };
        let q = (span / 4).max(1);
        (
            per_bar(c.plan.fight_bar, c.plan.fight_bar + q),
            per_bar(c.plan.end_bar + 1 - q, c.plan.end_bar + 1),
        )
    }

    #[test]
    fn two_winds_write_parts_that_hold_every_rule() {
        for (guide, seed) in [(&JAZZ, 1), (&JAZZ, 2), (&JAZZ, 3), (&GENERAL, 4), (&GENERAL, 5)] {
            let c = case(["TRUMPET", "CLARINET"], 30, seed, guide);
            assert!(c.plan.middle.is_some());
            let parts = write_parts(&c.brief(guide, seed, [None, None]));
            check(&c, &parts, &[None, None]);
            // the same brief, the same parts; another seed, another tune
            assert_eq!(parts, write_parts(&c.brief(guide, seed, [None, None])));
            assert_ne!(parts, write_parts(&c.brief(guide, seed + 100, [None, None])));
            for k in 0..2 {
                let met = hits_met(&c, &parts, k);
                assert!(
                    met >= 0.7,
                    "seed {seed}: fighter {k} meets {met:.2} of its hits\n{}",
                    show(&c, &parts)
                );
                // every phrase has a first and a last note, and the long ones a top
                let tunes = c.plan.phrases.iter().filter(|p| p.tune == k).count();
                let firsts = parts[k].iter().filter(|n| n.first).count();
                assert!(
                    firsts + 2 >= tunes && firsts <= tunes,
                    "{firsts} firsts for {tunes} phrases"
                );
                assert_eq!(firsts, parts[k].iter().filter(|n| n.last).count());
                assert!(parts[k].iter().filter(|n| n.peak).count() >= tunes / 2);
            }
            let (early, late) = busyness(&c, &parts);
            assert!(
                late > early + 0.5,
                "seed {seed}: {early:.2} notes a bar early, {late:.2} late"
            );
        }
    }

    /// "How busy": a step up writes one fighter more notes and a step down fewer, every rule still held.
    #[test]
    fn how_busy_moves_a_fighters_note_count_and_keeps_every_rule() {
        for (names, guide) in [(["TRUMPET", "CLARINET"], &JAZZ), (["CLARINET", "TUBA"], &GENERAL)] {
            for k in 0..2 {
                let count = |step: i32| -> usize {
                    (1u64..=5)
                        .map(|seed| {
                            let c = case(names, 30, seed, guide);
                            let mut brief = c.brief(guide, seed, [None, None]);
                            brief.busy[k] = step;
                            let parts = write_parts(&brief);
                            check(&c, &parts, &[None, None]);
                            parts[k].len()
                        })
                        .sum()
                };
                let (sparser, usual, busier) = (count(-1), count(0), count(1));
                assert!(
                    sparser < usual && usual < busier,
                    "{}: {sparser}, {usual}, {busier}",
                    names[k]
                );
            }
        }
    }

    #[test]
    fn a_bass_fighter_plays_the_bass_line_and_takes_its_turns() {
        let c = case(["TRUMPET", "TUBA"], 26, 3, &JAZZ);
        let parts = write_parts(&c.brief(&JAZZ, 3, [None, None]));
        check(&c, &parts, &[None, None]);
        for n in &parts[1] {
            let bar = n.s.div_euclid(16) as usize;
            let want = if c.plan.tune(bar) == Some(1) {
                Kind::Tune
            } else {
                Kind::Bass
            };
            assert_eq!(n.kind, want, "bar {bar}\n{}", show(&c, &parts));
        }
        assert!(parts[1].iter().any(|n| n.kind == Kind::Tune) && parts[1].iter().any(|n| n.kind == Kind::Bass));
        // a bass bar starts on the chord's root
        for bar in c.plan.fight_bar..c.plan.end_bar {
            if c.plan.tune(bar) == Some(1) {
                continue;
            }
            let Some(first) = parts[1].iter().find(|n| n.s == bar as i64 * 16) else {
                continue;
            };
            let root = parse_chord(&c.harmony.chords[bar]).unwrap().root;
            assert_eq!(first.midi.rem_euclid(12), root, "bar {bar}\n{}", show(&c, &parts));
        }
        // the tuba is too slow for sixteenth runs at this tempo
        assert!(parts[1].windows(2).all(|w| w[1].s - w[0].s >= 2));
    }

    /// A fighter whose sheet backs with chords plays the bar's chord in the style's rhythm under the other fighter's
    /// tune (three or four notes where the harmony and the tune leave room), and its own tune's notes carry the
    /// chord notes a roll may add.
    #[test]
    fn a_chord_fighter_plays_the_chord_under_the_tune_and_can_roll_under_its_own() {
        for (names, guide) in [
            (["TRUMPET", "PIANO"], &JAZZ),
            (["ACOUSTIC", "VIOLIN"], &GENERAL),
            (["HARP", "UKULELE"], &GENERAL),
            (["ORGAN", "ELECTRIC"], &GENERAL),
            (["ACCORDION", "BASS GUITAR"], &JAZZ),
        ] {
            for seed in 1u64..=4 {
                let c = case(names, 30, seed, guide);
                let parts = write_parts(&c.brief(guide, seed, [None, None]));
                check(&c, &parts, &[None, None]);
                for k in 0..2 {
                    let sheet = sheet(names[k]).unwrap();
                    let Backing::Chords { voices, .. } = sheet.backing else {
                        assert!(parts[k].iter().all(|n| n.kind != Kind::Chord));
                        continue;
                    };
                    let chords: Vec<&Note> = parts[k].iter().filter(|n| n.kind == Kind::Chord).collect();
                    assert!(
                        chords.len() > 12,
                        "{}: {} chords\n{}",
                        names[k],
                        chords.len(),
                        show(&c, &parts)
                    );
                    for n in &chords {
                        assert_ne!(
                            c.plan.tune(n.s.div_euclid(16) as usize),
                            Some(k),
                            "{} at {}",
                            names[k],
                            n.s
                        );
                        assert!(n.with.len() < usize::from(voices));
                    }
                    // most chords are whole: the other part only now and then leaves room for fewer notes
                    let whole = chords
                        .iter()
                        .filter(|n| n.with.len() + 1 >= usize::from(voices).min(3))
                        .count();
                    assert!(
                        whole * 10 >= chords.len() * 7,
                        "{}: {whole} whole chords of {}\n{}",
                        names[k],
                        chords.len(),
                        show(&c, &parts)
                    );
                    // a sheet that rolls chords has the notes to roll under most of its tune
                    if sheet.uses().any(|(_, u)| u.way == Way::Roll) {
                        let tune: Vec<&Note> = parts[k].iter().filter(|n| n.kind == Kind::Tune).collect();
                        let with = tune.iter().filter(|n| !n.with.is_empty()).count();
                        assert!(with * 2 >= tune.len(), "{}: {with} of {}", names[k], tune.len());
                    }
                }
            }
        }
    }

    /// A drum fighter grooves under the other fighter's tune, busier as the fight goes on, and on its own turns
    /// plays a phrase of strokes that meets its hits. The other fighter writes as it would against anyone.
    #[test]
    fn a_drum_grooves_under_the_tune_and_plays_its_own_phrases() {
        for (names, guide) in [
            (["DRUMS", "TRUMPET"], &JAZZ),
            (["CLARINET", "SNARE DRUM"], &GENERAL),
            (["BASS DRUM", "VIOLIN"], &GENERAL),
            (["SNARE DRUM", "BASS DRUM"], &GENERAL),
        ] {
            for seed in 1u64..=4 {
                let c = case(names, 30, seed, guide);
                let parts = write_parts(&c.brief(guide, seed, [None, None]));
                check(&c, &parts, &[None, None]);
                assert_eq!(parts, write_parts(&c.brief(guide, seed, [None, None])));
                for k in 0..2 {
                    let Some(kit) = sheet(names[k]).unwrap().kit() else {
                        assert!(parts[k].iter().all(|n| n.strength.is_none()));
                        continue;
                    };
                    // (the backing hits' ghost strokes fall where the fighter moves, off the groove)
                    let (tune, back): (Vec<&Note>, Vec<&Note>) = parts[k]
                        .iter()
                        .filter(|n| n.tap.is_none())
                        .partition(|n| n.kind == Kind::Tune);
                    assert!(tune.len() > 20 && back.len() > 20, "{}\n{}", names[k], show(&c, &parts));
                    let met = hits_met(&c, &parts, k);
                    assert!(
                        met >= 0.7,
                        "{} meets {met:.2} of its hits\n{}",
                        names[k],
                        show(&c, &parts)
                    );
                    // every groove stroke is the kit's groove at the bar's level
                    for n in &back {
                        let bar = n.s.div_euclid(16);
                        let level = c.plan.level((bar * 16 + 8) as f64);
                        let slot = n.s.rem_euclid(16) as u8;
                        assert!(
                            kit.grooves[level].iter().any(|g| g.0 == slot),
                            "{} bar {bar} slot {slot}\n{}",
                            names[k],
                            show(&c, &parts)
                        );
                    }
                    // the phrases are marked as any fighter's
                    let firsts = parts[k].iter().filter(|n| n.first).count();
                    assert!(firsts >= 2 && firsts == parts[k].iter().filter(|n| n.last).count());
                }
            }
        }
    }

    /// A fighter whose sheet backs with an arpeggio plays the bar's chord a note at a time under the tune: chord
    /// notes only, in its backing range, moving every time, and more of them late in the fight than early.
    #[test]
    fn an_arpeggio_fighter_plays_the_chord_a_note_at_a_time() {
        for (names, guide) in [(["SYNTH", "TRUMPET"], &JAZZ), (["ELECTRIC", "SYNTH"], &GENERAL)] {
            for seed in 1u64..=4 {
                let c = case(names, 30, seed, guide);
                let parts = write_parts(&c.brief(guide, seed, [None, None]));
                check(&c, &parts, &[None, None]);
                let k = names.iter().position(|n| *n == "SYNTH").unwrap();
                let back: Vec<&Note> = parts[k].iter().filter(|n| n.kind == Kind::Backing).collect();
                assert!(back.len() > 40, "{}\n{}", back.len(), show(&c, &parts));
                for n in &back {
                    let chord = parse_chord(&c.harmony.chords[n.s.div_euclid(16) as usize])
                        .unwrap()
                        .pcs();
                    assert!(
                        chord.contains(&n.midi.rem_euclid(12)),
                        "at {}\n{}",
                        n.s,
                        show(&c, &parts)
                    );
                    assert!(n.len <= 2 && n.with.is_empty());
                }
                assert!(parts[k].iter().any(|n| n.kind == Kind::Tune));
                assert!(parts[k].iter().all(|n| n.kind != Kind::Chord && n.kind != Kind::Bass));
            }
        }
    }

    /// The mallet fighters: the marimba backs with chords and the timpani with the bass line, every rule held, and
    /// the turntables' stabs and the synth's lead write as any tune.
    #[test]
    fn the_struck_and_electronic_fighters_hold_every_rule() {
        for (names, guide) in [
            (["MARIMBA", "TIMPANI"], &GENERAL),
            (["TURNTABLES", "DRUMS"], &GENERAL),
            (["SYNTH", "TURNTABLES"], &JAZZ),
            (["TIMPANI", "TRUMPET"], &JAZZ),
            (["VIBRAPHONE", "TRUMPET"], &JAZZ),
        ] {
            for seed in 1u64..=4 {
                let c = case(names, 30, seed, guide);
                let parts = write_parts(&c.brief(guide, seed, [None, None]));
                check(&c, &parts, &[None, None]);
                for k in 0..2 {
                    assert!(parts[k].len() > 40, "{}\n{}", names[k], show(&c, &parts));
                    assert!(parts[k].iter().any(|n| n.kind == Kind::Tune));
                    if names[k] == "TIMPANI" {
                        assert!(parts[k].iter().any(|n| n.kind == Kind::Bass));
                    }
                    if ["MARIMBA", "VIBRAPHONE"].contains(&names[k])
                        || names[k] == "TURNTABLES" && names[1 - k] != "DRUMS"
                    {
                        assert!(parts[k].iter().any(|n| n.kind == Kind::Chord));
                    }
                }
            }
        }
    }

    #[test]
    fn every_guide_holds_every_rule() {
        for guide in ALL {
            for (i, names) in [
                ["TRUMPET", "TUBA"],
                ["PIANO", "VIOLIN"],
                ["DRUMS", "SYNTH"],
                ["SNARE DRUM", "BASS DRUM"],
                ["ACOUSTIC", "CONTRABASS"],
            ]
            .into_iter()
            .enumerate()
            {
                for seed in 1u64..=3 {
                    let seed = seed + 10 * i as u64;
                    let c = case(names, 30, seed, guide);
                    let parts = write_parts(&c.brief(guide, seed, [None, None]));
                    check(&c, &parts, &[None, None]);
                    for k in 0..2 {
                        assert!(parts[k].len() > 40, "{} {}\n{}", guide.name, names[k], show(&c, &parts));
                    }
                }
            }
        }
    }

    #[test]
    fn a_drum_plays_the_grooves_of_the_style() {
        // under the other fighter's tune the kit's strokes are the Latin guide's: a low stroke on one and on the
        // "and" of two, and nothing on beat two
        let c = case(["DRUMS", "TRUMPET"], 30, 2, &LATIN);
        let parts = write_parts(&c.brief(&LATIN, 2, [None, None]));
        let grooves = LATIN.groove.unwrap();
        let mut bars = 0;
        for bar in c.plan.fight_bar..=c.plan.end_bar {
            let b16 = bar as i64 * 16;
            // (the backing hits' ghost strokes fall where the fighter moves)
            let own: Vec<&Note> = parts[0]
                .iter()
                .filter(|n| n.s.div_euclid(16) == bar as i64 && n.tap.is_none())
                .collect();
            if c.plan.tune(bar) != Some(1) || own.iter().any(|n| n.kind != Kind::Backing) || own.is_empty() {
                continue;
            }
            bars += 1;
            assert!(
                grooves.iter().any(|g| own
                    .iter()
                    .all(|n| g.iter().any(|(slot, _, _)| i64::from(*slot) == n.s - b16))),
                "bar {bar}\n{}",
                show(&c, &parts)
            );
        }
        assert!(bars >= 6, "{bars} groove bars");
        // and a single drum plays the same groove on its head: the snare taps the low strokes, the bass drum
        // leaves the time-keeping out
        let c = case(["SNARE DRUM", "BASS DRUM"], 30, 2, &LATIN);
        let parts = write_parts(&c.brief(&LATIN, 2, [None, None]));
        check(&c, &parts, &[None, None]);
    }

    #[test]
    fn a_written_part_keeps_clear_of_a_fighter_the_composer_does_not_write() {
        // the other fighter (no sheet) drones a line that moves every bar
        let c = case(["CLARINET", "TARGET DUMMY"], 22, 2, &GENERAL);
        assert!(c.plan.middle.is_none());
        let line = |s: i64| Some(74 + (s.div_euclid(16) % 5) as i32);
        let lines: [Option<Line>; 2] = [None, Some(&line)];
        let parts = write_parts(&c.brief(&GENERAL, 2, lines));
        assert!(parts[1].is_empty() && parts[0].len() > 40);
        check(&c, &parts, &lines);
        // and with a fighter that sounds nothing: nothing to clash with
        let parts = write_parts(&c.brief(&GENERAL, 2, [None, None]));
        check(&c, &parts, &[None, None]);
    }

    #[test]
    fn short_and_empty_fights_write_something_sensible() {
        // three bars
        let c = case(["TRUMPET", "CLARINET"], 4, 1, &JAZZ);
        let parts = write_parts(&c.brief(&JAZZ, 1, [None, None]));
        check(&c, &parts, &[None, None]);
        assert!(!parts[0].is_empty() && !parts[1].is_empty());
        // a K.O. in the first bar
        let c = case(["TRUMPET", "CLARINET"], 2, 1, &JAZZ);
        check(&c, &write_parts(&c.brief(&JAZZ, 1, [None, None])), &[None, None]);
        // nobody lands a hit
        let (grid, harmony, _) = fight(["TRUMPET", "CLARINET"], 12, 1);
        let map = FightMap::of_events(
            &[],
            grid.s16,
            grid.t_fight,
            12.5 * grid.bar,
            0,
            [&Reads::ANY, &Reads::ANY],
        );
        let plan = SongPlan::new(&map, &harmony, &JAZZ, 0, true);
        let c = Case {
            harmony,
            map,
            plan,
            names: ["TRUMPET", "CLARINET"],
            grid,
        };
        let parts = write_parts(&c.brief(&JAZZ, 1, [None, None]));
        check(&c, &parts, &[None, None]);
        assert!(parts[0].len() > 10 && parts[1].len() > 10);
    }

    #[test]
    fn every_melody_style_writes_a_tune_in_range() {
        let c = case(["TRUMPET", "CLARINET"], 20, 6, &GENERAL);
        let mut seen = Vec::new();
        for lean in Style::ALL {
            let brief = Brief {
                lean,
                ..c.brief(&GENERAL, 6, [None, None])
            };
            let parts = write_parts(&brief);
            check(&c, &parts, &[None, None]);
            assert!(!seen.contains(&parts), "{lean:?} writes what another style wrote");
            seen.push(parts);
        }
    }

    #[test]
    fn a_chords_lowered_note_takes_the_place_of_the_step_over_it() {
        let c = case(["TRUMPET", "CLARINET"], 30, 1, &JAZZ);
        let b = c.brief(&JAZZ, 1, [None, None]);
        let w = Writer::new(&b);
        // the fixture's loop from bar 2: Dm Dm Gm Gm Bb7 A7 Dm A7, in D harmonic minor
        let pcs = |bar: i64| -> Vec<i32> { w.scale(bar, 60, 71).iter().map(|m| m % 12).collect() };
        assert_eq!(w.chord(6), "Bb7");
        // B flat 7 holds A flat, which the key lacks: A gives way to it and G stays (with the natural seventh, C)
        assert_eq!(pcs(6), [0, 2, 4, 5, 7, 8, 10]);
        // A7 holds the raised C sharp, the key's own leading note
        assert_eq!(w.chord(7), "A7");
        assert_eq!(pcs(7), [1, 2, 4, 5, 7, 9, 10]);
        // D minor: the key's notes with the natural seventh
        assert_eq!(pcs(2), [0, 2, 4, 5, 7, 9, 10]);
        // a chord whose own root the key lacks (E flat, the lowered second): E gives way, D stays
        let mut flat2 = w.spelled("Eb").unwrap();
        flat2.sort_unstable();
        assert_eq!(flat2, [1, 2, 3, 5, 7, 9, 10]);
        // E7 raises two notes: G sharp for G, B for B flat
        let mut e7 = w.spelled("E7").unwrap();
        e7.sort_unstable();
        assert_eq!(e7, [1, 2, 4, 5, 8, 9, 11]);
    }

    #[test]
    fn the_solo_closes_on_a_chord_note() {
        let c = case(["TRUMPET", "CLARINET"], 20, 1, &JAZZ);
        let b = c.brief(&JAZZ, 1, [None, None]);
        let from = 24 * 16;
        let solo = write_solo(&b, 0, from, 3);
        assert!(solo.len() >= 12, "{} notes", solo.len());
        assert!(
            solo.iter()
                .all(|n| n.kind == Kind::Tune && n.hit.is_none() && (62..=79).contains(&n.midi))
        );
        assert!(
            solo.windows(2)
                .all(|w| w[0].midi != w[1].midi && w[0].s + w[0].len <= w[1].s)
        );
        let last = solo.last().unwrap();
        assert!(last.last && last.len >= 4 && last.s + last.len <= from + 3 * 16);
        let chord = parse_chord(&c.harmony.chords[26]).unwrap().pcs();
        assert!(chord.contains(&last.midi.rem_euclid(12)));
        assert_eq!(solo, write_solo(&b, 0, from, 3));
        assert!(write_solo(&b, 0, from, 0).is_empty());
    }
}

#[cfg(test)]
mod backing_hits_tests {
    use super::tests::{Case, case, check, show};
    use super::*;
    use crate::composer2::guide::{GENERAL, JAZZ};
    use crate::composer2::idiom::sheet;
    use bf_core::fightfile::{HIT_LIMIT, HIT_LIMITS};

    const PAIRS: [[&str; 2]; 6] = [
        ["TRUMPET", "CLARINET"],
        ["PIANO", "FLUTE"],
        ["TUBA", "VIOLIN"],
        ["DRUMS", "TRUMPET"],
        ["HARP", "OBOE"],
        ["ACCORDION", "CELLO"],
    ];

    fn parts_with(c: &Case, seed: u64, backing: [Option<u8>; 2]) -> [Vec<Note>; 2] {
        let mut b = c.brief(
            if seed.is_multiple_of(2) { &JAZZ } else { &GENERAL },
            seed,
            [None, None],
        );
        b.backing = backing;
        write_parts(&b)
    }

    /// The moments a fighter backs on: its ordinary hits and light moments in the bars it backs, outside its moves.
    fn moments(c: &Case, k: usize) -> Vec<(i64, bool)> {
        let backs = |s: i64| {
            s >= c.map.fight16
                && s < c.map.end16
                && c.plan.tune(s.div_euclid(16) as usize) != Some(k)
                && !c.map.in_move(k, s as f64 * c.map.s16)
        };
        let mut out: Vec<(i64, bool)> = c.map.hits[k]
            .iter()
            .filter(|h| h.grade == Grade::Plain && !h.ko && !h.special && backs(h.s16) && !c.map.in_move(k, h.t))
            .map(|h| (h.s16, true))
            .chain(
                c.map.lights[k]
                    .iter()
                    .filter(|m| backs(m.s16) && !c.map.in_move(k, m.t))
                    .map(|m| (m.s16, false)),
            )
            .collect();
        out.sort();
        out
    }

    /// The share of spans (of `span` sixteenths) with a moment whose moment starts one of the fighter's notes.
    fn heard(c: &Case, part: &[Note], k: usize, span: i64) -> (usize, usize) {
        let ms = moments(c, k);
        let groups: std::collections::BTreeSet<i64> = ms.iter().map(|m| m.0.div_euclid(span)).collect();
        let heard = groups
            .iter()
            .filter(|g| {
                part.iter()
                    .any(|n| n.s.div_euclid(span) == **g && ms.iter().any(|m| m.0 == n.s))
            })
            .count();
        (heard, groups.len())
    }

    fn taps(part: &[Note]) -> impl Iterator<Item = &Note> {
        part.iter().filter(|n| n.tap.is_some())
    }

    #[test]
    fn backing_hits_are_heard_and_keep_every_rule() {
        let mut resumed = 0;
        for names in PAIRS {
            for seed in 1u64..=3 {
                let c = case(names, 30, seed, &GENERAL);
                let parts = parts_with(&c, seed, [Some(HIT_LIMIT); 2]);
                check(&c, &parts, &[None, None]);
                let text = show(&c, &parts);
                for k in 0..2 {
                    let sh = sheet(names[k]).unwrap();
                    let (heard, all) = heard(&c, &parts[k], k, 2);
                    let least = if sh.kit().is_some() {
                        0.9
                    } else if names[k] == "TUBA" {
                        0.25
                    } else {
                        0.6
                    };
                    assert!(
                        all < 15 || heard as f64 >= least * all as f64,
                        "{} seed {seed}: {heard} of {all}\n{text}",
                        names[k]
                    );
                    let ms = moments(&c, k);
                    for (i, n) in parts[k].iter().enumerate().filter(|(_, n)| n.tap.is_some()) {
                        let tap = n.tap.unwrap();
                        assert!(ms.iter().any(|m| m.0 == n.s), "{} at {} is no moment", names[k], n.s);
                        assert!((tap.t / c.map.s16 - n.s as f64).abs() <= 0.5 + 1e-9);
                        if tap.restrike || sh.kit().is_some() || n.kind == Kind::Bass {
                            continue;
                        }
                        // an answer: clear of the other fighter's tune notes, on the bar's chord, high in the range
                        assert!(
                            !parts[1 - k]
                                .iter()
                                .any(|o| o.kind == Kind::Tune && (o.s - n.s).abs() <= 1),
                            "{} answers on the tune at {}\n{text}",
                            names[k],
                            n.s
                        );
                        let (lo, hi) = sh.back;
                        assert!((lo..=hi).contains(&n.midi) && n.len <= ANSWER);
                        let chord = parse_chord(&c.harmony.chords[n.s.div_euclid(16) as usize])
                            .unwrap()
                            .pcs();
                        assert!(
                            chord.contains(&n.midi.rem_euclid(12)),
                            "{} off the chord at {}",
                            names[k],
                            n.s
                        );
                        if i > 0
                            && let Some(next) = parts[k].get(i + 1)
                            && next.s == n.s + n.len
                            && next.midi == parts[k][i - 1].midi
                            && parts[k][i - 1].s + parts[k][i - 1].len == n.s
                            && next.kind != Kind::Tune
                        {
                            resumed += 1;
                        }
                    }
                }
            }
        }
        assert!(resumed > 0, "a held note comes back after an answer");
    }

    #[test]
    fn the_note_limit_holds_for_every_setting() {
        for names in [["TRUMPET", "CLARINET"], ["PIANO", "FLUTE"], ["DRUMS", "TRUMPET"]] {
            for seed in 1u64..=3 {
                let c = case(names, 30, seed, &GENERAL);
                let mut last = usize::MAX;
                for limit in HIT_LIMITS {
                    let parts = parts_with(&c, seed, [Some(limit); 2]);
                    check(&c, &parts, &[None, None]);
                    let span = i64::from(limit);
                    let mut count = 0;
                    for k in 0..2 {
                        let starts: Vec<i64> = taps(&parts[k]).map(|n| n.s.div_euclid(span)).collect();
                        assert!(
                            starts.windows(2).all(|w| w[0] != w[1]),
                            "{} limit {limit}: two added notes in a span",
                            names[k]
                        );
                        count += starts.len();
                    }
                    // a looser limit never adds fewer notes (8, 4, 2, 1 sixteenths)
                    assert!(
                        last == usize::MAX || count >= last,
                        "{names:?} limit {limit}: {count} after {last}"
                    );
                    last = count;
                }
            }
        }
    }

    #[test]
    fn a_hit_beats_a_light_moment_in_one_span() {
        let mut both = 0;
        for names in PAIRS {
            for seed in 1u64..=3 {
                let c = case(names, 30, seed, &GENERAL);
                for limit in [4, 8] {
                    let parts = parts_with(&c, seed, [Some(limit); 2]);
                    let span = i64::from(limit);
                    for k in 0..2 {
                        let ms = moments(&c, k);
                        for n in taps(&parts[k]) {
                            let g = n.s.div_euclid(span);
                            let in_span: Vec<&(i64, bool)> = ms.iter().filter(|m| m.0.div_euclid(span) == g).collect();
                            if in_span.iter().any(|m| m.1) {
                                both += usize::from(in_span.iter().any(|m| !m.1));
                                assert!(
                                    in_span.iter().any(|m| m.1 && m.0 == n.s),
                                    "{} limit {limit}: a light moment played over a hit at {}",
                                    names[k],
                                    n.s
                                );
                            }
                        }
                    }
                }
            }
        }
        assert!(both > 0, "spans with a hit and a light moment");
    }

    #[test]
    fn switched_off_nothing_is_added() {
        for names in PAIRS {
            for seed in 1u64..=2 {
                let c = case(names, 30, seed, &GENERAL);
                let off = parts_with(&c, seed, [None; 2]);
                check(&c, &off, &[None, None]);
                assert!(off.iter().all(|p| taps(p).next().is_none()));
                // one fighter off, the other on
                let one = parts_with(&c, seed, [None, Some(HIT_LIMIT)]);
                assert!(taps(&one[0]).next().is_none());
            }
        }
    }

    /// The share of fighter `k`'s ordinary hits on its own turn, outside its moves and the closing breath (after
    /// the 10th sixteenth of a phrase's last bar), that start one of its notes.
    fn ordinary_met(c: &Case, part: &[Note], k: usize) -> Option<f64> {
        let (mut met, mut all) = (0, 0);
        for h in &c.map.hits[k] {
            let bar = h.s16.div_euclid(16) as usize;
            let closing = c.plan.phrase_at(bar).is_some_and(|p| p.bar + p.bars - 1 == bar);
            if h.grade != Grade::Plain
                || h.special
                || h.ko
                || c.plan.tune(bar) != Some(k)
                || c.map.in_move(k, h.s16 as f64 * c.map.s16)
                || h.s16 >= c.map.end16
                || (closing && h.s16.rem_euclid(16) >= 10)
            {
                continue;
            }
            all += 1;
            met += usize::from(part.iter().any(|n| n.s == h.s16));
        }
        (all > 0).then(|| met as f64 / all as f64)
    }

    #[test]
    fn every_ordinary_own_turn_hit_gets_a_note() {
        for names in [["TRUMPET", "CLARINET"], ["PIANO", "FLUTE"], ["HARP", "OBOE"]] {
            for seed in 1u64..=3 {
                let c = case(names, 30, seed, &GENERAL);
                let (on, off) = (
                    parts_with(&c, seed, [Some(HIT_LIMIT); 2]),
                    parts_with(&c, seed, [None; 2]),
                );
                for k in 0..2 {
                    let (Some(a), Some(b)) = (ordinary_met(&c, &on[k], k), ordinary_met(&c, &off[k], k)) else {
                        continue;
                    };
                    assert!(a >= b, "{} seed {seed}: {a:.2} with, {b:.2} without", names[k]);
                    assert!(a >= 0.9, "{} seed {seed}: {a:.2}\n{}", names[k], show(&c, &on));
                }
            }
        }
    }

    #[test]
    fn a_bass_line_only_restrikes_and_a_drum_ghosts() {
        let (mut bass, mut ghosts) = (0, 0);
        for seed in 1u64..=3 {
            let c = case(["TUBA", "VIOLIN"], 30, seed, &GENERAL);
            let parts = parts_with(&c, seed, [Some(HIT_LIMIT); 2]);
            for (i, n) in parts[0].iter().enumerate().filter(|(_, n)| n.tap.is_some()) {
                bass += 1;
                assert_eq!(n.kind, Kind::Bass, "the bass line adds no notes above itself");
                if n.tap.unwrap().restrike {
                    assert_eq!(n.midi, parts[0][i - 1].midi);
                }
            }
            let c = case(["SNARE DRUM", "TRUMPET"], 30, seed, &GENERAL);
            let parts = parts_with(&c, seed, [Some(HIT_LIMIT); 2]);
            for n in taps(&parts[0]) {
                ghosts += 1;
                assert_eq!(n.strength, Some(GHOST));
                assert!(!n.tap.unwrap().restrike);
                assert!(n.len <= 2);
            }
        }
        assert!(bass > 0 && ghosts > 0);
    }
}
