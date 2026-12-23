//! Bar Fight's written turns (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): Composer 2 writing a
//! match of two-bar turns instead of a boxing fight. The steps are boxing's, over a plan of the match's turns
//! ([`SongPlan::of_turns`]):
//!
//! - the writer writes each turn's tune for the shooter's side alone, a two-bar phrase, at one busyness all match;
//!   nobody backs it, and the other side is silent;
//! - the performer plays each turn at the turn's own place on the technique ramp: cooler riffs and techniques up to
//!   the last turns before the K.O. window, never more notes and never higher ones;
//! - the tune shows the shot: it gives way to the gestures of the wind-up, stops when the thing leaves, and what flies
//!   and what strikes is drawn after the attack ([`super::strikes`]); it answers when the blow has rung out, and rests
//!   in a pop's empty beat;
//! - a special's two bars are a fanfare of the whole side together on its one bus: a ball alone plays as written,
//!   two in unison, three or four in a chord under the tune's note, inside the instrument's tune range;
//! - the opening bar plays the turn order, one note per ball in its side's instrument, then VS by both, timed by
//!   [`bf_barfight::time::opening`] (on eighths, on sixteenths with four a side) and played through the band's
//!   swing; the line-up card shows each note when it sounds ([`opening_times`]). Where the match starts aiming at once,
//!   these notes are the first turn's aim;
//! - the winning side plays two bars of victory together: a victory solo ([`writer::write_solo`]) voiced as a
//!   fanfare.
//!
//! The band and the master play every blow's kit themselves (`bf_sound::music::late`), so the written score asks the
//! drummer for no kicks.

use bf_barfight::time::VICTORY_BARS;
use bf_core::harmony::Harmony;
use bf_picture::page::OpeningTimes;
use bf_sound::music::MusicCtx;
use bf_sound::music::bar::{BarScore, Blow, SEAM_IN, StrikeNote, Strikes};
use bf_sound::music::written::{Written, WrittenNote, WrittenPart};
use bf_sound::voice::engine2::play::Technique;

use super::fight_map::FightMap;
use super::guide;
use super::idiom::{self, Idiom};
use super::performer::{self, Clock, Told};
use super::plan::SongPlan;
use super::strikes::{Act, Call, Figures};
use super::writer::{self, Brief, Kind, Note};
use crate::composed_parts;
use crate::error::ContentError;
use crate::personality::personality;

/// How much a whole side playing together stands over its shooter alone, dB: two players' unison, and as much for
/// a chord (the most the level window lets a part stand out).
pub const TOGETHER_DB: f64 = 3.0;

/// `10 log10(n)`: the level `n` equal voices add up to over one, dB (`n` from 0 to 4).
const VOICES_DB: [f64; 5] = [0.0, 0.0, 3.01, 4.77, 6.02];

/// The longest a grace note is, seconds (the performer's): no chord is built under one.
const GRACE: f64 = 0.06;

/// Composer 2 for a Bar Fight: reads the match's fight map, plans a phrase a turn, writes each turn's tune for the
/// shooter's side, performs it at the turn's place on the technique ramp, makes a special's turn a fanfare of the
/// whole side, adds the opening's turn order and VS, and the winning side's two victory bars; then hands the build
/// the written score ([`MusicCtx::written`]) and gives back what the sides strike at the blows ([`Strikes`]). Both sides
/// are written (a pinned line has no place in a Bar Fight).
///
/// `calls` are the turns' attacks, one for each turn of `score`. `swung` is the band's swing: where a note written on a
/// sixteenth of the song sounds, in sixteenths.
///
/// # Errors
/// A side's instrument has no idiom sheet, or a chord of the fight's harmony has no tones in a side's range.
pub fn write_turns(
    theme: &str,
    ctx: &mut MusicCtx,
    score: &BarScore,
    calls: &[Option<Call>],
    swung: &dyn Fn(f64) -> f64,
) -> Result<Strikes, ContentError> {
    let ff = ctx.ff;
    let names = ctx.show.names.clone();
    let sheet_of = |k: usize| {
        idiom::sheet(&names[k]).ok_or_else(|| {
            ContentError::Sound(format!(
                "{} has no idiom sheet, so Composer 2 cannot write its Bar Fight turns",
                names[k]
            ))
        })
    };
    let sheets = [sheet_of(0)?, sheet_of(1)?];
    let grid = ctx.show.grid.clone();
    let mut map = FightMap::read(ctx.rec, ctx.show, [&sheets[0].reads, &sheets[1].reads]);
    let plan = SongPlan::of_turns(&map, score);
    // a side's hits are heard in its own turns only (damage left on a ball goes off in the other side's aim bar)
    for (k, hits) in map.hits.iter_mut().enumerate() {
        hits.retain(|h| plan.tune(bar_of(h.s16)) == Some(k));
    }
    let guide = guide::guide_of(theme);
    let tuning = |k: usize| ff.music.tuning.get(&names[k]);
    let brief = Brief {
        map: &map,
        plan: &plan,
        harmony: &ctx.harmony,
        guide,
        sheets: sheets.map(Some),
        people: [personality(&names[0]), personality(&names[1])],
        lines: [None, None],
        bass: None,
        lean: composed_parts::style_of(ff.music.melody_style.as_deref()),
        seed: ff.music.music_seed,
        busy: [0, 1].map(|k| tuning(k).map_or(0, |t| t.busy)),
        backing: [None, None],
    };
    let mut parts = writer::write_parts(&brief);
    // only the shooter's side, in its own turn's bars; the opening (VS too) has the video's first bar to itself, so the
    // first turn's tune starts in its hit bar
    for (k, part) in parts.iter_mut().enumerate() {
        part.retain(|n| bar_of(n.s) > 0 && plan.tune(bar_of(n.s)) == Some(k));
    }
    let clock = Clock { s16: grid.s16, swung };
    let team = |k: usize| score.lineup.iter().filter(|&&side| usize::from(side) == k).count();
    let mut written = Written::default();
    let when = opening_times(score, &clock);
    let mut strikes = Strikes {
        opening: when.notes.iter().copied().zip(score.lineup.iter().copied()).collect(),
        vs: Some(when.vs),
        ..Strikes::default()
    };
    for k in 0..2 {
        let sheet = sheets[k];
        let take = performer::Take {
            seed: ff.music.music_seed,
            showy: tuning(k).map_or(0, |t| t.showy),
            hits_db: 0.0,
            bold: true,
        };
        let mut notes = performer::perform(&parts[k], k, &map, &plan, sheet, guide, &clock, take);
        let figures = Figures {
            sheet,
            harmony: &ctx.harmony,
            score,
        };
        let shot = Shots {
            k,
            figures: &figures,
            calls,
            vs: when.vs,
        }
        .written(&mut notes)?;
        notes.extend(
            performer::perform_told(&shot.flights, sheet, guide, &clock)
                .into_iter()
                .map(|(n, _)| n),
        );
        notes.sort_by(|a, b| a.t.total_cmp(&b.t));
        for turn in score.turns.iter().filter(|t| t.special() && usize::from(t.side) == k) {
            let bars = (grid.bar_t(turn.aim_bar as f64), grid.bar_t(turn.aim_bar as f64 + 2.0));
            together(&mut notes, team(k), bars, &ctx.harmony, sheet)?;
        }
        notes.extend(
            performer::perform_told(&shot.winds, sheet, guide, &clock)
                .into_iter()
                .map(|(n, _)| n),
        );
        notes.sort_by(|a, b| a.t.total_cmp(&b.t));
        // the opening's notes are struck, each as loud as the next (the first is the landing's own chord)
        let opening = opening(k, score, sheet, &ctx.harmony, grid.s16)?;
        let side = if k == 0 { -OPENING_WIDE } else { OPENING_WIDE };
        let balls = performer::perform_alone(&opening, sheet, guide, &clock, 0.0, None);
        let balls = balls
            .into_iter()
            .filter(|n| n.t > SEAM_IN && n.t < when.vs - 1e-6)
            .map(|note| StrikeNote { note, pan: side });
        let mut struck: Vec<StrikeNote> = balls.collect();
        for (told, whole) in shot.strikes {
            let mut played = performer::perform_told(&told, sheet, guide, &clock);
            if whole {
                // a special's strike is the whole side's
                let mut places: Vec<f64> = played.iter().map(|(_, pan)| *pan).collect();
                places.sort_by(f64::total_cmp);
                places.dedup();
                let mut all = Vec::new();
                for place in places {
                    let mut here: Vec<WrittenNote> = played
                        .iter()
                        .filter(|(_, pan)| *pan == place)
                        .map(|(n, _)| n.clone())
                        .collect();
                    let always = (f64::NEG_INFINITY, f64::INFINITY);
                    together(&mut here, team(k), always, &ctx.harmony, sheet)?;
                    all.extend(here.into_iter().map(|n| (n, place)));
                }
                played = all;
            }
            struck.extend(played.into_iter().map(|(note, pan)| StrikeNote { note, pan }));
        }
        for act in shot.acts {
            strikes.acts.push((act.told[0].t, k as u8, act.lufs));
            let played = performer::perform_told(&act.told, sheet, guide, &clock);
            struck.extend(played.into_iter().map(|(note, pan)| StrikeNote { note, pan }));
        }
        strikes.room.extend(shot.room);
        struck.sort_by(|a, b| a.note.t.total_cmp(&b.note.t));
        strikes.notes[k] = struck;
        let solo = match (score.ko, score.victory) {
            (Some((_, w)), Some(v)) if usize::from(w) == k => {
                let tune = writer::write_solo(&brief, k, v as i64 * 16, VICTORY_BARS);
                let mut solo = performer::perform_solo(&tune, sheet, guide, &clock);
                together(
                    &mut solo,
                    team(k),
                    (f64::NEG_INFINITY, f64::INFINITY),
                    &ctx.harmony,
                    sheet,
                )?;
                solo
            }
            _ => Vec::new(),
        };
        let part = WrittenPart {
            notes,
            solo,
            // a drum's strokes keep the balance its voice has
            own_levels: sheet.kit().is_some(),
        };
        written.parts.insert(names[k].clone(), part);
    }
    ctx.written = Some(written);
    Ok(strikes)
}

/// How far to its side a ball's note of the opening lies, beside the side's own place.
const OPENING_WIDE: f64 = 0.4;
/// The other side's chord of a moment both sides strike (0:00, the K.O.), under the one that owns it, dB.
const OTHER_DB: f64 = -4.0;
/// How long after VS the first turn's thing may leave, in beats, where the match starts aiming at once.
const AFTER_VS: f64 = 0.75;

/// What the band gives while a second act sounds, dB.
const ACT_ROOM: f64 = -9.0;

/// What a side plays around the blows.
struct Shot {
    /// The gestures and flights, on the side's own bus with its tune.
    flights: Vec<Told>,
    /// The same of the attacks that are heard as themselves: the shooter's alone, whatever the side plays with it.
    winds: Vec<Told>,
    /// The strikes, a group at a time, each with whether the whole side plays it.
    strikes: Vec<(Vec<Told>, bool)>,
    /// The second acts' sounds.
    acts: Vec<Act>,
    /// Where the band makes room: from when to when, seconds, and by how much, dB.
    room: Vec<(f64, f64, f64)>,
}

/// Side `k` at work on the match's blows.
struct Shots<'a> {
    k: usize,
    figures: &'a Figures<'a>,
    /// The turns' attacks.
    calls: &'a [Option<Call>],
    /// When VS sounds, seconds.
    vs: f64,
}

impl Shots<'_> {
    /// The side's flights and strikes of the whole match; its tune, `notes`, gives way to them: one line, never two.
    fn written(&self, notes: &mut Vec<WrittenNote>) -> Result<Shot, ContentError> {
        let (k, score, figures) = (self.k, self.figures.score, self.figures);
        let beat = score.bar / 4.0;
        let mut out = Shot {
            flights: Vec::new(),
            winds: Vec::new(),
            strikes: Vec::new(),
            acts: Vec::new(),
            room: Vec::new(),
        };
        let mut quiet: Vec<(f64, f64)> = score.rests();
        let mut last: Option<&Call> = None;
        for (turn, call) in score.turns.iter().zip(self.calls) {
            let one = turn.hit_bar() as f64 * score.bar;
            let (left, fired): (Vec<&Blow>, Vec<&Blow>) = turn.blows.iter().partition(|b| b.t < one - 1e-6);
            // what an earlier shot left on a ball goes off, and then its ring
            for (i, b) in (0..).zip(left) {
                if usize::from(b.by) == k {
                    out.strikes.push((figures.goes_off(b.t, last, i)?, false));
                }
                // whoever has the turn waits for it
                quiet.push((b.t, b.t + beat / 2.0));
            }
            let Some(call) = call else { continue };
            if usize::from(turn.side) != k {
                // what this side's dome throws back at the shooter
                for b in fired.iter().filter(|b| usize::from(b.by) == k) {
                    out.strikes.push((vec![figures.throws_back(b.t, call)?], false));
                }
                continue;
            }
            last = Some(call);
            if fired.is_empty() {
                continue;
            }
            // the opening's own notes are the first turn's aim
            let opening = turn.aim_bar == 0 && score.opens_aiming();
            let from = if opening {
                quiet.push((0.0, one));
                (self.vs - one) / beat + AFTER_VS
            } else {
                f64::NEG_INFINITY
            };
            let flight = figures.flight(turn, call, from)?;
            let strikes = figures.strikes(turn, call)?;
            let acts = figures.act(turn, call)?;
            let mut leaves = one + call.leaves * beat;
            for (i, n) in flight.iter().enumerate() {
                // the tune is out of the way of a gesture, and does not come back for less than a beat between two
                let to = (n.t + n.dur).max(n.t + beat / 2.0);
                let next = flight.get(i + 1).map_or(leaves, |n| n.t);
                let to = if call.heard() && next - to < beat {
                    to.max(next)
                } else {
                    to
                };
                if n.t < leaves - 1e-6 {
                    quiet.push((n.t, to));
                }
            }
            leaves = leaves.min(one - beat / 2.0);
            let sounding = strikes.iter().chain(acts.iter().flat_map(|a| &a.told));
            let rung = sounding.map(|n| n.t + n.dur);
            let end = rung.fold(turn.blows.last().map_or(one, |b| b.t) + beat, f64::max);
            // the band is back first, the tune answers a beat after the blow
            let eighth = beat / 2.0;
            quiet.push((leaves, (end / eighth - 1e-3).ceil() * eighth));
            out.room.extend(figures.room(turn, call));
            for act in &acts {
                let till = act.told.iter().map(|n| n.t + n.dur).fold(0.0, f64::max);
                out.room.push((act.told[0].t, till, ACT_ROOM));
            }
            out.acts.extend(acts);
            if call.heard() {
                out.winds.extend(flight);
                // (a chord that is written out is the whole side's already, and the K.O. is always everybody's)
                let (ko, strikes): (Vec<Told>, Vec<Told>) = strikes.into_iter().partition(|n| score.is_ko(n.t));
                let written = strikes.iter().any(|n| !n.with.is_empty());
                out.strikes.push((strikes, turn.special() && !written));
                out.strikes.push((ko, turn.special()));
            } else {
                out.flights.extend(flight);
                out.strikes.push((strikes, turn.special()));
            }
        }
        for (t, side) in score.stings() {
            if usize::from(side) == k {
                let sting = figures.sting(t)?;
                quiet.push((t, t + sting.dur));
                out.strikes.push((vec![sting], false));
            }
        }
        // both sides' chords land at 0:00, at VS and at the K.O.
        let first = score.lineup.first().is_none_or(|&s| usize::from(s) == k);
        let under = |own: bool, mut n: Told| {
            n.db = if own { 0.0 } else { OTHER_DB };
            vec![n]
        };
        out.strikes
            .push((under(first, figures.chord(SEAM_IN, 0.45 * beat)?), false));
        out.strikes.push((under(true, figures.chord(self.vs, beat)?), false));
        if let Some((ko, winner)) = score.ko {
            let won = usize::from(winner) == k;
            let struck = out.strikes.iter().flat_map(|(n, _)| n).any(|n| (n.t - ko).abs() < 1e-3);
            if !struck {
                out.strikes.push((under(won, figures.chord(ko, 1.5 * beat)?), false));
            }
            // (it is held until all of it winds down)
            for n in out.strikes.iter_mut().flat_map(|(n, _)| n) {
                if (n.t - ko).abs() < 1e-3 {
                    n.dur = 1.5 * beat;
                }
            }
            quiet.push((ko, f64::INFINITY));
        }
        silence(notes, &quiet);
        Ok(out)
    }
}

/// Takes out of the tune `notes` every note that starts in one of the stretches `quiet` (seconds) and lets none ring
/// into one.
fn silence(notes: &mut Vec<WrittenNote>, quiet: &[(f64, f64)]) {
    // the shortest a cut note may be, seconds: under it, it is a click
    const LEAST: f64 = 0.05;
    notes.retain_mut(|n| {
        for &(a, b) in quiet {
            if a - 0.02 <= n.t && n.t < b - 0.02 {
                return false;
            }
            if n.t < a && n.t + n.play.dur > a {
                n.play.dur = a - n.t;
                n.play.tie = false;
                n.cap = n.cap.min(n.play.dur + 0.1);
                if let Some(lift) = n.play.pedals.lift {
                    n.play.pedals.lift = Some(lift.min(n.play.dur));
                }
            }
        }
        n.play.dur >= LEAST
    });
}

/// The bar sixteenth `s16` of the song is in.
fn bar_of(s16: i64) -> usize {
    usize::try_from(s16.div_euclid(16)).unwrap_or(0)
}

/// How long the opening's VS is held, sixteenths: a beat.
const VS_LEN: i64 = 4;

/// The opening bar as the music writes it (ruling R37): the sixteenth of each ball's note in line-up order (the
/// opening side's first ball first), then VS's, as [`bf_barfight::time::opening`] times them for the line-up's team
/// size (both sides have as many balls).
fn opening_sixteenths(score: &BarScore) -> (Vec<i64>, i64) {
    let balls = u8::try_from(score.lineup.len().div_ceil(2)).unwrap_or(u8::MAX);
    let when = bf_barfight::time::opening(balls);
    (when.notes.iter().map(|&s| i64::from(s)).collect(), i64::from(when.vs))
}

/// When a note of the opening the clock sounds at `t` starts: never sooner than [`SEAM_IN`], so nothing starts on
/// sample 0, where the video loops.
fn seam_in(t: f64) -> f64 {
    t.max(SEAM_IN)
}

/// When the music plays the opening bar's notes (design 7, OP1): each ball's note in line-up order, then VS, on the
/// sixteenths it writes them on ([`bf_barfight::time::opening`]) sounded through `clock`, the band's swing, as
/// [`write_turns`] plays them: the first [`SEAM_IN`] in. A swinging band sounds an off-beat note late, so the
/// line-up card is given these times to show each ball's note and VS as they sound
/// (`bf_picture::page::BarArt::opening`).
pub fn opening_times(score: &BarScore, clock: &Clock) -> OpeningTimes {
    let (notes, vs) = opening_sixteenths(score);
    let at = |s: i64| seam_in(clock.at(s));
    OpeningTimes {
        notes: notes.into_iter().map(at).collect(),
        vs: at(vs),
    }
}

/// Side `k`'s notes of the opening bar, on the sixteenths the line-up card shows them on ([`opening_sixteenths`],
/// [`opening_times`]): one note per ball of the side where its turn comes in the line-up, held up to the next
/// ball's, rising through the chord from the tone nearest the middle of the instrument's tune range; then VS on
/// that tone, a beat. A kit strikes its middle piece.
fn opening(k: usize, score: &BarScore, sheet: &Idiom, harmony: &Harmony, s16: f64) -> Result<Vec<Note>, ContentError> {
    let tones_at = |s: i64| -> Result<Vec<i32>, ContentError> {
        if sheet.kit().is_some() {
            return Ok(vec![sheet.centre]);
        }
        let chord = harmony.chord_at(s as f64 * s16 + 1e-6);
        let tones = harmony
            .chord_tones(sheet.tune.0, sheet.tune.1, chord)
            .map_err(|e| ContentError::Sound(format!("the opening of the {}: {e}", sheet.name)))?;
        Ok(if tones.is_empty() { vec![sheet.centre] } else { tones })
    };
    // the tone nearest the middle (the lower of two as near)
    let home = |tones: &[i32]| {
        (0..tones.len())
            .min_by_key(|&i| ((tones[i] - sheet.centre).abs(), tones[i]))
            .unwrap_or(0)
    };
    let note = |s: i64, len: i64, midi: i32, first: bool, last: bool| Note {
        s,
        len,
        midi,
        kind: Kind::Tune,
        hit: None,
        damage: 0.0,
        first,
        last,
        peak: false,
        grace: None,
        with: Vec::new(),
        strength: None,
        tap: None,
    };
    let (notes, vs) = opening_sixteenths(score);
    // the sixteenth of the line-up's `i`th ball, VS's after the last
    let at = |i: usize| notes.get(i).copied().unwrap_or(vs);
    let tones = tones_at(0)?;
    let mut out = Vec::new();
    for (i, _) in score
        .lineup
        .iter()
        .enumerate()
        .filter(|(_, side)| usize::from(**side) == k)
    {
        let ball = out.len();
        let midi = tones[(home(&tones) + ball) % tones.len()];
        out.push(note(at(i), at(i + 1) - at(i), midi, ball == 0, false));
    }
    let tones = tones_at(vs)?;
    out.push(note(vs, VS_LEN, tones[home(&tones)], out.is_empty(), true));
    Ok(out)
}

/// The whole side of `team` balls together on its one bus, for the notes starting from `from` up to `to`: a ball
/// alone plays as written; two in unison (each note [`TOGETHER_DB`] up, as two players are); three or four a chord,
/// the note on top and under it the chord's nearest tones inside the instrument's tune range, one a ball, the chord
/// [`TOGETHER_DB`] over the note alone. A kit, and a note with no chord tone under it in the range, play in unison;
/// a grace note keeps its single voice.
pub(super) fn together(
    notes: &mut Vec<WrittenNote>,
    team: usize,
    (from, to): (f64, f64),
    harmony: &Harmony,
    sheet: &Idiom,
) -> Result<(), ContentError> {
    if team < 2 {
        return Ok(());
    }
    let mut added = Vec::new();
    for n in notes.iter_mut().filter(|n| from - 1e-9 <= n.t && n.t < to) {
        let top = n.play.midi.round() as i32;
        let mut under = Vec::new();
        if team >= 3 && sheet.kit().is_none() && n.play.dur > GRACE && top > sheet.tune.0 {
            let chord = harmony.chord_at(n.t + 1e-6);
            let tones = harmony
                .chord_tones(sheet.tune.0, top - 1, chord)
                .map_err(|e| ContentError::Sound(format!("the fanfare of the {}: {e}", sheet.name)))?;
            // one voice a ball, at most the four voices the level table knows
            under = tones
                .into_iter()
                .rev()
                .take((team - 1).min(VOICES_DB.len() - 2))
                .collect();
        }
        if under.is_empty() {
            n.db += TOGETHER_DB;
            continue;
        }
        n.db += TOGETHER_DB - VOICES_DB[under.len() + 1];
        for m in under {
            // a note of the chord, played as the tune's note is, without its slides
            let mut v = n.clone();
            v.play.midi = f64::from(m) + (n.play.midi - n.play.midi.round());
            (v.play.slur_from, v.play.bend, v.play.scoop, v.play.vibrato, v.play.tie) = (None, None, None, None, false);
            if matches!(v.play.technique, Technique::Harmonic(_) | Technique::Hammer) {
                v.play.technique = Technique::Normal;
            }
            v.showy = false;
            added.push(v);
        }
    }
    notes.extend(added);
    // time order, each chord's top note first
    notes.sort_by(|a, b| a.t.total_cmp(&b.t));
    Ok(())
}

#[cfg(test)]
mod tests {
    use bf_barfight::cues::{A3, Shown};
    use bf_barfight::kit;
    use bf_core::fightfile::FightFile;
    use bf_sound::music::bar::{BarTurn, Blow};
    use bf_sound::music::written::{NoteKind, WrittenNote};

    use super::*;
    use crate::bar_soundtrack::tests::{bar_file, ko_match};
    use crate::bar_soundtrack::{BarSound, bar_context};
    use crate::composer2::idiom::sheet;

    /// The theme the tests write under.
    const THEME: &str = "big_top";

    /// FLUTE (side A) against TROMBONE, `balls` a side: a real match gives the show and the recording, and over
    /// them a scripted score: the real line-up, K.O. and victory, and a turn for every two bars up to the K.O. turn,
    /// the sides taking turns from the opening side, turn 4 a special, each shot landing on its turn's one.
    fn scripted(balls: u8) -> (FightFile, BarSound) {
        let mut ff = bar_file(balls);
        ff.music.theme = THEME.into();
        let m = ko_match(&ff, 1);
        let mut sound = BarSound::of(&m).expect("the match's sound");
        let ko_turn = m.ko_turn.expect("a K.O. turn");
        let first = bf_barfight::time::ko_turns(&m.clock)[0];
        let opener = sound.score.lineup[0];
        let aims = |n: u32| (m.clock.t_aim(n) / m.clock.bar).round() as usize;
        let side = |n: u32| if n % 2 == 1 { opener } else { 1 - opener };
        let attack = |n: u32| usize::from(n == 4);
        sound.score.turns = (1..=ko_turn)
            .map(|n| BarTurn {
                side: side(n),
                aim_bar: aims(n),
                level: Some(attack(n) as u8),
                blows: vec![Blow {
                    t: m.clock.t_one(n),
                    by: side(n),
                    ..Blow::default()
                }],
                ramp: (f64::from(n - 1) / f64::from(first - 4)).min(1.0),
                ..BarTurn::default()
            })
            .collect();
        sound.score.moments = Vec::new();
        sound.calls = (1..=ko_turn)
            .map(|n| {
                let kit = kit::kit(&sound.show.names[usize::from(side(n))])?;
                Some(Call {
                    shown: Shown {
                        fighter: kit.fighter,
                        attack: attack(n),
                        copied: false,
                    },
                    flight: kit.attack.flight,
                    landing: kit.attack.landing,
                    form: (n == 4).then(|| kit.specials[0].form),
                    leaves: A3,
                    gestures: Vec::new(),
                    corners: Vec::new(),
                    before: 0,
                })
            })
            .collect();
        (ff, sound)
    }

    /// One side's written part of a match: its tune and flights, its strikes, its victory.
    struct Side {
        notes: Vec<WrittenNote>,
        struck: Vec<StrikeNote>,
        solo: Vec<WrittenNote>,
    }

    /// What both sides of the scripted match play, side A's first, and when the opening's notes and VS sound.
    fn written(ff: &FightFile, sound: &BarSound) -> ([Side; 2], Strikes) {
        let mut build = bar_context(sound, ff).expect("the context");
        let strikes = write_turns(THEME, &mut build.ctx, &sound.score, &sound.calls, &|s| s).expect("the turns");
        let written = build.ctx.written.as_ref().expect("a written score");
        let sides = [0, 1].map(|k| {
            let part = written.parts.get(&sound.show.names[k]).cloned().unwrap_or_default();
            Side {
                notes: part.notes,
                struck: strikes.notes[k].clone(),
                solo: part.solo,
            }
        });
        (sides, strikes)
    }

    /// The bar a note starts in (a grace note a hair before a bar line counts for that bar).
    fn bar_of(sound: &BarSound, n: &WrittenNote) -> usize {
        ((n.t + 0.07) / sound.score.bar).floor() as usize
    }

    /// Only the shooter's side plays in a turn: no other side's tune or strike and nobody's backing; and the shooter
    /// plays.
    #[test]
    fn only_the_shooter_plays() {
        let (ff, sound) = scripted(2);
        let (sides, _) = written(&ff, &sound);
        let t_ko = sound.show.t_ko;
        let owner = |bar: usize| {
            let mut turns = sound.score.turns.iter();
            let turn = turns.find(|t| t.aim_bar <= bar && bar < t.aim_bar + 2);
            turn.map(|t| usize::from(t.side))
        };
        for (k, side) in sides.iter().enumerate() {
            for n in side.notes.iter().filter(|n| bar_of(&sound, n) > 0) {
                assert_eq!(owner(bar_of(&sound, n)), Some(k), "side {k} plays at {:.3} s", n.t);
                assert!(n.kind != NoteKind::Backing && n.kind != NoteKind::Chord, "{n:?}");
            }
            for n in side.struck.iter().map(|s| &s.note) {
                let bar = bar_of(&sound, n);
                // (0:00, VS and the K.O. are both sides')
                if bar > 0 && n.t < t_ko - 1e-3 {
                    assert_eq!(owner(bar), Some(k), "side {k} strikes at {:.3} s", n.t);
                }
            }
        }
        let aims = |t: &&BarTurn| sound.score.bar * (t.aim_bar as f64 + 1.0) < t_ko && t.aim_bar > 0;
        for turn in sound.score.turns.iter().filter(aims) {
            let k = usize::from(turn.side);
            let plays = sides[k].notes.iter().any(|n| bar_of(&sound, n) == turn.aim_bar);
            assert!(plays, "side {k} is silent in its turn from bar {}", turn.aim_bar);
        }
    }

    /// Every blow has its strike, on its instant; and it comes out of a breath: neither side plays in the eighth
    /// before it, and the tune is out of its way.
    #[test]
    fn a_breath_before_every_strike() {
        let (ff, sound) = scripted(2);
        let (sides, _) = written(&ff, &sound);
        let eighth = sound.score.bar / 8.0;
        for (turn, call) in sound.score.turns.iter().zip(&sound.calls) {
            assert!(!call.as_ref().is_some_and(Call::through), "a call that breathes");
            let k = usize::from(turn.side);
            let t = turn.blows[0].t;
            let on = |s: &&StrikeNote| (s.note.t - t).abs() < 1e-3;
            assert!(sides[k].struck.iter().any(|s| on(&s)), "no strike at {t:.3} s");
            for side in &sides {
                for n in &side.notes {
                    let clear = n.t + n.play.dur <= t - eighth + 1e-3 || n.t >= t + eighth - 0.02;
                    assert!(clear, "a note at {:.3} s in the way of the blow at {t:.3} s", n.t);
                }
            }
        }
    }

    /// Each side stays in its instrument's tune range (the turns, the fanfare's chord, the victory), or, in an attack that
    /// is heard as itself, in the range of its special moves; and the technique ramp never takes a turn higher: at the
    /// top of the ramp no turn reaches above where it does at the bottom.
    #[test]
    fn notes_in_their_range() {
        let (ff, sound) = scripted(3);
        let (sides, _) = written(&ff, &sound);
        for (k, side) in sides.iter().enumerate() {
            let s = sheet(&sound.show.names[k]).expect("a sheet");
            assert!(!side.notes.is_empty() && !side.solo.is_empty() || k != sound.show.win);
            let struck = side.struck.iter().map(|s| &s.note);
            for n in side.notes.iter().chain(&side.solo).chain(struck) {
                let m = n.play.midi.round() as i32;
                let fired = |t: &BarTurn| (t.aim_bar..t.aim_bar + 2).contains(&bar_of(&sound, n));
                let turn = sound.score.turns.iter().position(|t| fired(t));
                let own = turn.is_some_and(|i| sound.calls[i].as_ref().is_some_and(Call::heard));
                let range = if own {
                    s.tune.0.min(s.back.0)..=s.top
                } else {
                    s.tune.0..=s.tune.1
                };
                assert!(range.contains(&m), "{}: {m} at {:.3} s", s.name, n.t);
            }
        }
        // the same match with every turn at one end of the ramp, then at the other
        let at = |ramp: f64| {
            let mut sound = sound.clone();
            for t in &mut sound.score.turns {
                t.ramp = ramp;
            }
            written(&ff, &sound).0
        };
        let (low, high) = (at(0.0), at(1.0));
        for turn in &sound.score.turns {
            let top = |sides: &[Side; 2]| {
                let notes = sides[usize::from(turn.side)].notes.iter();
                let mine = notes.filter(|n| (turn.aim_bar..turn.aim_bar + 2).contains(&bar_of(&sound, n)));
                mine.map(|n| n.play.midi.round() as i32).max()
            };
            assert!(
                top(&high) <= top(&low),
                "turn from bar {}: {:?} at the top, {:?} at the bottom",
                turn.aim_bar,
                top(&high),
                top(&low)
            );
        }
    }

    /// The victory is two bars of the winning side together (three balls: a chord), right where the score puts
    /// it; the losing side has none, and nobody plays between the K.O. and the victory.
    #[test]
    fn victory_is_two_bars() {
        let (ff, sound) = scripted(3);
        let (sides, _) = written(&ff, &sound);
        let (win, v) = (sound.show.win, sound.score.victory.expect("a victory bar"));
        let solo = &sides[win].solo;
        assert!(sides[1 - win].solo.is_empty(), "the losing side plays a victory");
        let bars: Vec<usize> = solo.iter().map(|n| bar_of(&sound, n)).collect();
        assert!(
            bars.iter().all(|&b| b == v || b == v + 1),
            "{bars:?} against bars {v} and {}",
            v + 1
        );
        assert!(bars.contains(&v) && bars.contains(&(v + 1)), "{bars:?}");
        let together = solo
            .iter()
            .filter(|n| solo.iter().filter(|o| (o.t - n.t).abs() < 1e-9).count() == 3)
            .count();
        assert!(together > 0, "the three balls never play together");
        for side in &sides {
            let struck = side.struck.iter().map(|s| &s.note);
            assert!(
                side.notes.iter().chain(struck).all(|n| n.t <= sound.show.t_ko + 1e-3),
                "a note after the K.O."
            );
        }
    }

    /// The opening plays the turn order as `bf_barfight::time::opening` times it for the music and the line-up card
    /// alike (ruling R37): both sides land together at 0:00 where the video loops, [`SEAM_IN`] in, the opening ball's
    /// own note among them; then one note a ball, its side's, on eighths (on sixteenths with four a side); then VS by
    /// both.
    #[test]
    fn opening_plays_the_order() {
        for balls in 1..=4 {
            let (ff, sound) = scripted(balls);
            let (sides, strikes) = written(&ff, &sound);
            let lineup = &sound.score.lineup;
            assert_eq!(lineup.len(), 2 * usize::from(balls));
            let when = bf_barfight::time::opening(balls);
            let s16 = sound.score.bar / 16.0;
            let order: Vec<(f64, u8)> = when
                .notes
                .iter()
                .zip(lineup)
                .map(|(&s, &side)| ((f64::from(s) * s16).max(SEAM_IN), side))
                .collect();
            assert_eq!(strikes.opening, order, "{balls} a side");
            let vs = f64::from(when.vs) * s16;
            assert_eq!(strikes.vs, Some(vs), "{balls} a side");
            let plays = |k: usize, t: f64| sides[k].struck.iter().any(|s| (s.note.t - t).abs() < 1e-6);
            for t in [SEAM_IN, vs] {
                assert!(plays(0, t) && plays(1, t), "{balls} a side: not both at {t:.3} s");
            }
            for &(t, side) in &order[1..] {
                assert!(plays(usize::from(side), t), "{balls} a side: no note at {t:.3} s");
            }
            let all = sides.iter().flat_map(|s| &s.struck).map(|s| s.note.t);
            let before: Vec<f64> = all.filter(|t| (SEAM_IN + 1e-6..vs - 1e-6).contains(t)).collect();
            // (a side of three or four strikes a ball's note alone too)
            assert_eq!(before.len(), order.len() - 1, "{balls} a side: {before:?}");
        }
    }
}
