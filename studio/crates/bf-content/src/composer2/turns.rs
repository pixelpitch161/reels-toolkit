//! Bar Fight's written turns (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): Composer 2 writing a
//! match of two-bar turns instead of a boxing fight. The steps are boxing's, over a plan of the match's turns
//! ([`SongPlan::of_turns`]):
//!
//! - the writer writes each turn's tune for the shooter's side alone, a two-bar phrase, at one busyness all match;
//!   nobody backs it, and the other side is silent;
//! - the performer plays each turn at the turn's own place on the technique ramp: cooler riffs and techniques up to
//!   the last turns before the K.O. window, never more notes and never higher ones;
//! - a special's two bars are a fanfare of the whole side together on its one bus: a ball alone plays as written,
//!   two in unison, three or four in a chord under the tune's note, inside the instrument's tune range;
//! - the opening bar plays the turn order, one note per ball in its side's instrument, then VS by both, timed by
//!   [`bf_barfight::time::opening`] (on eighths, on sixteenths with four a side) and played through the band's
//!   swing; the line-up card shows each note when it sounds ([`opening_times`]);
//! - the winning side plays two bars of victory together: a victory solo ([`writer::write_solo`]) voiced as a
//!   fanfare.
//!
//! The band plays every hit itself (`Bed::play_bar_fight`), so the written score asks the drummer for no kicks.

use bf_barfight::time::VICTORY_BARS;
use bf_core::harmony::Harmony;
use bf_picture::page::OpeningTimes;
use bf_sound::music::MusicCtx;
use bf_sound::music::bar::{BarScore, SEAM_IN};
use bf_sound::music::written::{Written, WrittenNote, WrittenPart};
use bf_sound::voice::engine2::play::Technique;

use super::fight_map::FightMap;
use super::guide;
use super::idiom::{self, Idiom};
use super::performer::{self, Clock};
use super::plan::SongPlan;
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
/// the written score ([`MusicCtx::written`]). Both sides are written (a pinned line has no place in a Bar Fight).
///
/// `swung` is the band's swing: where a note written on a sixteenth of the song sounds, in sixteenths.
///
/// # Errors
/// A side's instrument has no idiom sheet, or a chord of the fight's harmony has no tones in a side's range.
pub fn write_turns(
    theme: &str,
    ctx: &mut MusicCtx,
    score: &BarScore,
    swung: &dyn Fn(f64) -> f64,
) -> Result<(), ContentError> {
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
    for k in 0..2 {
        let sheet = sheets[k];
        let take = performer::Take {
            seed: ff.music.music_seed,
            showy: tuning(k).map_or(0, |t| t.showy),
            hits_db: 0.0,
        };
        let mut notes = performer::perform(&parts[k], k, &map, &plan, sheet, guide, &clock, take);
        for turn in score.turns.iter().filter(|t| t.special && usize::from(t.side) == k) {
            let bars = (grid.bar_t(turn.aim_bar as f64), grid.bar_t(turn.aim_bar as f64 + 2.0));
            together(&mut notes, team(k), bars, &ctx.harmony, sheet)?;
        }
        let opening = opening(k, score, sheet, &ctx.harmony, grid.s16)?;
        let mut all = performer::perform_alone(&opening, sheet, guide, &clock, 0.0, None);
        // nothing starts on sample 0, where the video loops: the first ball's note starts a hair in
        for n in &mut all {
            n.t = seam_in(n.t);
        }
        all.append(&mut notes);
        all.sort_by(|a, b| a.t.total_cmp(&b.t));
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
            notes: all,
            solo,
            // a drum's strokes keep the balance its voice has
            own_levels: sheet.kit().is_some(),
        };
        written.parts.insert(names[k].clone(), part);
    }
    ctx.written = Some(written);
    Ok(())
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
fn together(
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
    use bf_core::fightfile::FightFile;
    use bf_sound::music::bar::BarTurn;
    use bf_sound::music::written::{NoteKind, WrittenNote};

    use super::*;
    use crate::bar_soundtrack::tests::{bar_file, ko_match};
    use crate::bar_soundtrack::{BarSound, bar_context};
    use crate::composer2::idiom::sheet;

    /// The theme the tests write under.
    const THEME: &str = "big_top";

    /// FLUTE (side A) against TROMBONE, `balls` a side: a real match gives the show and the recording, and over
    /// them a scripted score: the real line-up, K.O. and victory, and a turn for every two bars up to the K.O. turn,
    /// the sides taking turns from the opening side, turn 4 a special, each hit on its turn's one.
    fn scripted(balls: u8) -> (FightFile, BarSound) {
        let mut ff = bar_file(balls);
        ff.music.theme = THEME.into();
        let m = ko_match(&ff, 1);
        let mut sound = BarSound::of(&m).expect("the match's sound");
        let ko_turn = m.ko_turn.expect("a K.O. turn");
        let first = m.clock.ko_turns()[0];
        let opener = sound.score.lineup[0];
        sound.score.turns = (1..=ko_turn)
            .map(|n| BarTurn {
                side: if n % 2 == 1 { opener } else { 1 - opener },
                aim_bar: 2 * n as usize - 1,
                special: n == 4,
                hits: vec![m.clock.t_one(n)],
                pops: Vec::new(),
                low_sting: None,
                ramp: (f64::from(n - 1) / f64::from(first - 4)).min(1.0),
            })
            .collect();
        (ff, sound)
    }

    /// The written parts of the scripted match of `balls` a side, side A's first: `(fight notes, victory)` each.
    fn written(ff: &FightFile, sound: &BarSound) -> [(Vec<WrittenNote>, Vec<WrittenNote>); 2] {
        let mut build = bar_context(sound, ff).expect("the context");
        write_turns(THEME, &mut build.ctx, &sound.score, &|s| s).expect("the turns");
        let written = build.ctx.written.as_ref().expect("a written score");
        [0, 1].map(|k| {
            let part = written.parts.get(&sound.show.names[k]).cloned().unwrap_or_default();
            (part.notes, part.solo)
        })
    }

    /// The bar a note starts in (a grace note a hair before a bar line counts for that bar).
    fn bar_of(sound: &BarSound, n: &WrittenNote) -> usize {
        ((n.t + 0.07) / sound.score.bar).floor() as usize
    }

    /// Only the shooter's side plays in a turn: no other side's tune and nobody's backing; and the shooter plays.
    #[test]
    fn only_the_shooter_plays() {
        let (ff, sound) = scripted(2);
        let parts = written(&ff, &sound);
        let owner = |bar: usize| {
            sound
                .score
                .turns
                .iter()
                .find(|t| t.aim_bar <= bar && bar < t.aim_bar + 2)
                .map(|t| usize::from(t.side))
        };
        for (k, (notes, _)) in parts.iter().enumerate() {
            for n in notes.iter().filter(|n| bar_of(&sound, n) > 0) {
                assert_eq!(owner(bar_of(&sound, n)), Some(k), "side {k} plays at {:.3} s", n.t);
                assert!(n.kind != NoteKind::Backing && n.kind != NoteKind::Chord, "{n:?}");
            }
        }
        let t_ko = sound.show.t_ko;
        for turn in sound
            .score
            .turns
            .iter()
            .filter(|t| sound.score.bar * (t.aim_bar as f64 + 1.0) < t_ko)
        {
            let k = usize::from(turn.side);
            let plays = parts[k].0.iter().any(|n| bar_of(&sound, n) == turn.aim_bar);
            assert!(plays, "side {k} is silent in its turn from bar {}", turn.aim_bar);
        }
    }

    /// Each side stays in its instrument's tune range everywhere (the turns, the fanfare's chord, the opening, the
    /// victory), and the technique ramp never takes a turn higher: at the top of the ramp no turn reaches above
    /// where it does at the bottom.
    #[test]
    fn notes_in_their_range() {
        let (ff, sound) = scripted(3);
        let parts = written(&ff, &sound);
        for (k, (notes, solo)) in parts.iter().enumerate() {
            let s = sheet(&sound.show.names[k]).expect("a sheet");
            assert!(!notes.is_empty() && !solo.is_empty() || k != sound.show.win);
            for n in notes.iter().chain(solo) {
                let m = n.play.midi.round() as i32;
                assert!((s.tune.0..=s.tune.1).contains(&m), "{}: {m} at {:.3} s", s.name, n.t);
            }
        }
        // the same match with every turn at one end of the ramp, then at the other
        let at = |ramp: f64| {
            let mut sound = sound.clone();
            for t in &mut sound.score.turns {
                t.ramp = ramp;
            }
            written(&ff, &sound)
        };
        let (low, high) = (at(0.0), at(1.0));
        for turn in &sound.score.turns {
            let k = usize::from(turn.side);
            let top = |parts: &[(Vec<WrittenNote>, Vec<WrittenNote>); 2]| {
                parts[k]
                    .0
                    .iter()
                    .filter(|n| (turn.aim_bar..turn.aim_bar + 2).contains(&bar_of(&sound, n)))
                    .map(|n| n.play.midi.round() as i32)
                    .max()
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
        let parts = written(&ff, &sound);
        let (win, v) = (sound.show.win, sound.score.victory.expect("a victory bar"));
        let solo = &parts[win].1;
        assert!(parts[1 - win].1.is_empty(), "the losing side plays a victory");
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
        for (notes, _) in &parts {
            assert!(
                notes.iter().all(|n| n.t <= sound.show.t_ko + 1e-6),
                "a note after the K.O."
            );
        }
    }

    /// The opening bar plays the turn order as `bf_barfight::time::opening` times it for the music and the line-up
    /// card alike (ruling R37): one note per ball, the line-up's side for each, the opening side first, on eighths
    /// (on sixteenths with four a side), the first [`SEAM_IN`] in, where the video loops; then VS, both sides
    /// together, a beat inside the opening bar. So turn 1's aim bar is its shooter's alone, whatever the team size.
    #[test]
    fn opening_plays_the_order() {
        for balls in 1..=4 {
            let (ff, sound) = scripted(balls);
            let parts = written(&ff, &sound);
            let lineup = &sound.score.lineup;
            assert_eq!(lineup.len(), 2 * usize::from(balls));
            let when = bf_barfight::time::opening(balls);
            let s16 = sound.score.bar / 16.0;
            let vs = f64::from(when.vs) * s16;
            let mut starts: Vec<(f64, usize)> = Vec::new();
            for (k, (notes, _)) in parts.iter().enumerate() {
                starts.extend(notes.iter().filter(|n| bar_of(&sound, n) == 0).map(|n| (n.t, k)));
            }
            starts.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut want: Vec<(f64, usize)> = lineup
                .iter()
                .zip(&when.notes)
                .map(|(&side, &s)| ((f64::from(s) * s16).max(SEAM_IN), usize::from(side)))
                .collect();
            want.extend([(vs, 0), (vs, 1)]);
            assert_eq!(starts.len(), want.len(), "{balls} a side: {starts:?}");
            for ((t, k), (wt, wk)) in starts.iter().zip(&want) {
                assert!(
                    (t - wt).abs() < 1e-6 && k == wk,
                    "{balls} a side: {starts:?}, not {want:?}"
                );
            }
            // VS and its beat end inside the opening bar, and only turn 1's shooter plays in its aim bar
            for (notes, _) in &parts {
                let mut vs_notes = notes.iter().filter(|n| (n.t - vs).abs() < 1e-6);
                assert!(
                    vs_notes.all(|n| n.t + n.play.dur <= sound.score.bar + 1e-6),
                    "{balls} a side: VS rings into turn 1"
                );
            }
            let first = &sound.score.turns[0];
            let other = &parts[1 - usize::from(first.side)].0;
            assert!(
                other.iter().all(|n| bar_of(&sound, n) != first.aim_bar),
                "{balls} a side: the other side plays in turn 1's aim bar"
            );
        }
    }
}
