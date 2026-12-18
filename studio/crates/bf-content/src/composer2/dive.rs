//! Stage Dive's written turns (design `docs/studio/2026-12-17-stage-dive-design.md` section 7): Bar Fight's written
//! turns ([`super::turns`]) for a line-up of up to six instruments. Each instrument is written as Bar Fight writes a
//! side, through a [`Brief`] whose seat 0 holds that instrument's idiom sheet and whose plan gives it the tune in its
//! own movers' turns ([`SongPlan::of_turns`] with its turns as side 0's), so the same writer and performer serve any
//! instrument:
//!
//! - only the mover plays, on its own instrument: a two-bar phrase a turn at one busyness all match, its technique
//!   at the turn's place on the ramp (the coolest riffs and techniques in the last turns before the K.O. window,
//!   never more notes and never higher ones);
//! - the tune walks with the mover's steps ([`walk`]): a short note on each step, a scale step apart, up or down to
//!   the note that lands with the push on the one;
//! - a special is a fanfare of the whole side together: the mover's tune in unison or a chord of its instrument's
//!   players ([`super::turns`]' `together`), and the side's other instrument (a mixed pair's) playing it too, moved
//!   into its own range; a Free For All's fighter plays alone;
//! - the opening bar under the line-up card ([`opening`]): each fighter one note, the opener's side first, VS by
//!   every instrument, then the coin as it lands on the card; a Free For All's card shows every fighter in its drawn
//!   turn order instead of VS and the coin, so its opening is the fighters' notes in that order alone;
//! - a round card's sting: the round winner's instrument, three notes on beats 3 and 4 ([`sting`]);
//! - the winning side's two victory bars, every instrument of it together.
//!
//! A falling fighter's note is the score's ([`bf_sound::music::bar::score_dive`]), and the band plays every push.

use bf_core::event::{Event, Value};
use bf_core::harmony::Harmony;
use bf_sound::music::MusicCtx;
use bf_sound::music::bar::{BarScore, BarTurn, SEAM_IN};
use bf_sound::music::written::{Written, WrittenNote, WrittenPart};
use bf_sound::voice::engine2::play::Play;

use super::fight_map::FightMap;
use super::guide;
use super::idiom::{self, Idiom};
use super::performer::{self, Clock};
use super::plan::SongPlan;
use super::turns::together;
use super::writer::{self, Brief, Kind, Note};
use crate::bar_soundtrack::VICTORY_BARS;
use crate::composed_parts;
use crate::error::ContentError;
use crate::personality::personality;

/// The sixteenth of the opening bar where every instrument plays VS: after the last fighter's note, before the coin
/// lands. The fighters' notes come before it: on eighths up to three fighters, on sixteenths up to six, and spread
/// evenly over its six sixteenths with seven or eight (squads of 4 v 3 or 4 v 4), one note each.
pub const VS_AT: i64 = 6;

/// The sixteenth of the opening bar where the coin lands on the line-up card (`bf_picture`'s `COIN_LANDS`, two
/// beats), and the opener's instrument plays it.
pub const COIN_AT: i64 = 8;

/// How long VS and the coin are held, sixteenths.
const OPENING_LEN: i64 = 2;

/// A step's note, sixteenths: short.
const STEP_LEN: i64 = 1;

/// The note a push lands with when the writer left none on the one, sixteenths.
const ONE_LEN: i64 = 4;

/// A round sting's three notes: where each starts after beat 3 of the card's first bar, and how long it is, in
/// sixteenths (beat 3, its "and", beat 4).
const STING: [(i64, i64); 3] = [(0, 2), (2, 2), (4, 4)];

/// Composer 2 for a Stage Dive: writes every instrument of `score.voices` (see the module notes) and hands the build
/// the written score ([`MusicCtx::written`]), each instrument's part under its roster name.
///
/// `lineup` is each fighter's side and instrument (its index in `score.voices`), in the opening's order: the
/// opener's side first, its first fighter's instrument playing the coin (a Free For All, one side a fighter: its
/// drawn turn order, with no VS and no coin).
/// `swung` is the band's swing: where a note written on a sixteenth of the song sounds, in sixteenths.
///
/// # Errors
/// An instrument has no idiom sheet, or a chord of the match's harmony has no tones in an instrument's range.
pub fn write_dive_turns(
    theme: &str,
    ctx: &mut MusicCtx,
    score: &BarScore,
    lineup: &[(u8, u8)],
    swung: &dyn Fn(f64) -> f64,
) -> Result<(), ContentError> {
    let ff = ctx.ff;
    let sheets: Vec<&'static Idiom> = score
        .voices
        .iter()
        .map(|name| {
            idiom::sheet(name).ok_or_else(|| {
                ContentError::Sound(format!(
                    "{name} has no idiom sheet, so Composer 2 cannot write its Stage Dive turns"
                ))
            })
        })
        .collect::<Result<_, _>>()?;
    let grid = ctx.show.grid.clone();
    let guide = guide::guide_of(theme);
    let clock = Clock { s16: grid.s16, swung };
    let harmony = &ctx.harmony;
    let t_ko = ctx.show.t_ko;
    // the winning side's instruments, the one that leads the victory first
    let winners: Vec<usize> = match (score.ko, score.victory) {
        (Some((_, w)), Some(_)) => {
            let mut v: Vec<usize> = lineup.iter().filter(|f| f.0 == w).map(|f| usize::from(f.1)).collect();
            v.sort_unstable();
            v.dedup();
            v
        }
        _ => Vec::new(),
    };
    let mut fight: Vec<Vec<WrittenNote>> = Vec::with_capacity(sheets.len());
    let mut lead_solo = Vec::new();
    for (v, &sheet) in sheets.iter().enumerate() {
        let name = &score.voices[v];
        // this instrument's turns as side 0's, every other turn as side 1's
        let mine = BarScore {
            turns: score
                .turns
                .iter()
                .filter(|t| !t.hits.is_empty())
                .map(|t| BarTurn {
                    side: u8::from(usize::from(t.voice) != v),
                    ..t.clone()
                })
                .collect(),
            ..score.clone()
        };
        let events = pushes(&mine, sheet);
        let ko_mine = mine
            .turns
            .iter()
            .any(|t| t.side == 0 && t.hits.iter().any(|h| (h - t_ko).abs() < 0.05));
        let map = FightMap::of_events(
            &events,
            grid.s16,
            grid.t_fight,
            t_ko,
            usize::from(!ko_mine),
            [&sheet.reads, &sheet.reads],
        );
        let plan = SongPlan::of_turns(&map, &mine);
        let tuning = ff.music.tuning.get(name);
        let brief = Brief {
            map: &map,
            plan: &plan,
            harmony,
            guide,
            sheets: [Some(sheet), None],
            people: [personality(name), None],
            lines: [None, None],
            bass: None,
            lean: composed_parts::style_of(ff.music.melody_style.as_deref()),
            seed: ff.music.music_seed.wrapping_add(v as u64),
            busy: [tuning.map_or(0, |t| t.busy), 0],
            backing: [None, None],
        };
        let [mut part, _] = writer::write_parts(&brief);
        part.retain(|n| plan.tune(bar_of(n.s)) == Some(0));
        for turn in mine.turns.iter().filter(|t| t.side == 0) {
            walk(&mut part, turn, sheet, harmony, grid.s16)?;
        }
        let take = performer::Take {
            seed: ff.music.music_seed,
            showy: tuning.map_or(0, |t| t.showy),
            hits_db: 0.0,
        };
        fight.push(performer::perform(&part, 0, &map, &plan, sheet, guide, &clock, take));
        if winners.first() == Some(&v)
            && let Some(bar) = score.victory
        {
            let tune = writer::write_solo(&brief, 0, bar as i64 * 16, VICTORY_BARS);
            lead_solo = performer::perform_solo(&tune, sheet, guide, &clock);
        }
    }
    // the fanfares: the mover's instrument together, the side's other instrument with it
    let players = |side: u8, v: usize| lineup.iter().filter(|f| f.0 == side && usize::from(f.1) == v).count();
    for turn in score.turns.iter().filter(|t| t.special && !t.hits.is_empty()) {
        let v = usize::from(turn.voice);
        let bars = (grid.bar_t(turn.aim_bar as f64), grid.bar_t(turn.aim_bar as f64 + 2.0));
        let tune: Vec<WrittenNote> = fight[v]
            .iter()
            .filter(|n| bars.0 - 1e-9 <= n.t && n.t < bars.1)
            .cloned()
            .collect();
        together(&mut fight[v], players(turn.side, v), bars, harmony, sheets[v])?;
        for w in side_voices(lineup, turn.side).into_iter().filter(|&w| w != v) {
            let mut copy = moved_into(&tune, sheets[w]);
            together(&mut copy, players(turn.side, w), bars, harmony, sheets[w])?;
            fight[w].append(&mut copy);
            fight[w].sort_by(|a, b| a.t.total_cmp(&b.t));
        }
    }
    let mut written = Written::default();
    let opener = lineup.first().map(|f| f.1);
    let w_side = score.ko.map(|(_, w)| w);
    for (v, &sheet) in sheets.iter().enumerate() {
        let mut all = Vec::new();
        let (opening, knots) = opening(v as u8, lineup, opener, sheet, harmony, grid.s16)?;
        let mut played = performer::perform_alone(&opening, sheet, guide, &clock, 0.0, None);
        retime(&mut played, &knots, &clock);
        all.extend(played);
        // nothing starts on sample 0, where the video loops
        for n in &mut all {
            n.t = n.t.max(SEAM_IN);
        }
        for &(t, _) in score.round_stings.iter().filter(|s| usize::from(s.1) == v) {
            let notes = sting(t, sheet, harmony, grid.s16)?;
            all.extend(performer::perform_alone(&notes, sheet, guide, &clock, 1.0, None));
        }
        all.append(&mut fight[v]);
        all.sort_by(|a, b| a.t.total_cmp(&b.t));
        let solo = match w_side {
            Some(side) if winners.contains(&v) => {
                let mut solo = if winners.first() == Some(&v) {
                    lead_solo.clone()
                } else {
                    moved_into(&lead_solo, sheet)
                };
                let span = (f64::NEG_INFINITY, f64::INFINITY);
                together(&mut solo, players(side, v), span, harmony, sheet)?;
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
        written.parts.insert(score.voices[v].clone(), part);
    }
    ctx.written = Some(written);
    Ok(())
}

/// The bar sixteenth `s16` of the song is in.
fn bar_of(s16: i64) -> usize {
    usize::try_from(s16.div_euclid(16)).unwrap_or(0)
}

/// The instruments of side `side`, each once, in their order in the score.
fn side_voices(lineup: &[(u8, u8)], side: u8) -> Vec<usize> {
    let mut v: Vec<usize> = lineup
        .iter()
        .filter(|f| f.0 == side)
        .map(|f| usize::from(f.1))
        .collect();
    v.sort_unstable();
    v.dedup();
    v
}

/// The pushes of side 0's turns of `score` as the fight map reads hits: each lands on its time, by side 0 on side 1,
/// a special's as no ordinary attack of `sheet`'s.
fn pushes(score: &BarScore, sheet: &Idiom) -> Vec<Event> {
    let plain = sheet.reads.plain_hits.first().copied().unwrap_or("shot");
    let mut events: Vec<Event> = score
        .turns
        .iter()
        .filter(|t| t.side == 0)
        .flat_map(|t| t.hits.iter().map(move |&h| (h, t.special)))
        .map(|(t, special)| Event {
            t,
            kind: "hit".to_string(),
            fields: vec![
                Value::Int(0),
                Value::Int(1),
                Value::Float(10.0),
                Value::Float(0.0),
                Value::Float(0.0),
                Value::Str(if special { "special" } else { plain }.to_string()),
                Value::Int(0),
            ],
        })
        .collect();
    events.sort_by(|a, b| a.t.total_cmp(&b.t));
    events
}

/// The scale's notes in `sheet`'s tune range, low to high.
fn scale_in(sheet: &Idiom, harmony: &Harmony) -> Vec<i32> {
    (sheet.tune.0..=sheet.tune.1)
        .filter(|m| harmony.scale.contains(&(m - harmony.key_pc).rem_euclid(12)))
        .collect()
}

/// The chord tones at sixteenth `s` in `sheet`'s tune range (its middle piece for a kit, or where the chord has none
/// there).
fn tones_at(s: i64, sheet: &Idiom, harmony: &Harmony, s16: f64) -> Result<Vec<i32>, ContentError> {
    if sheet.kit().is_some() {
        return Ok(vec![sheet.centre]);
    }
    let chord = harmony.chord_at(s as f64 * s16 + 1e-6);
    let tones = harmony
        .chord_tones(sheet.tune.0, sheet.tune.1, chord)
        .map_err(|e| ContentError::Sound(format!("the {}: {e}", sheet.name)))?;
    Ok(if tones.is_empty() { vec![sheet.centre] } else { tones })
}

/// The index of the tone of `tones` nearest the middle of the instrument (the lower of two as near).
fn home(tones: &[i32], sheet: &Idiom) -> usize {
    (0..tones.len())
        .min_by_key(|&i| ((tones[i] - sheet.centre).abs(), tones[i]))
        .unwrap_or(0)
}

/// A tune note of the writer's, `len` sixteenths from `s`.
fn tune_note(s: i64, len: i64, midi: i32) -> Note {
    Note {
        s,
        len,
        midi,
        kind: Kind::Tune,
        hit: None,
        damage: 0.0,
        first: false,
        last: false,
        peak: false,
        grace: None,
        with: Vec::new(),
        strength: None,
        tap: None,
    }
}

/// The tune walks with the mover's steps in `turn` (ST3): the note on the one of its second bar (the writer's, or
/// the chord tone nearest the instrument's middle when it left none) is where the walk lands; each step gets a short
/// note, a scale step apart, walking up to it from below when the tune comes from below (or there is no room above),
/// else down from above. What the writer put from the first step up to the one gives way, and a note before the
/// first step ends there. A kit strikes its middle piece on each step.
fn walk(part: &mut Vec<Note>, turn: &BarTurn, sheet: &Idiom, harmony: &Harmony, s16: f64) -> Result<(), ContentError> {
    let aim16 = turn.aim_bar as i64 * 16;
    let one16 = aim16 + 16;
    let mut steps: Vec<i64> = turn
        .steps
        .iter()
        .map(|t| (t / s16).round() as i64)
        .filter(|s| (aim16..one16).contains(s))
        .collect();
    steps.dedup();
    let target = match part.iter().find(|n| n.s == one16) {
        Some(n) => n.midi,
        None => {
            let tones = tones_at(one16, sheet, harmony, s16)?;
            let midi = tones[home(&tones, sheet)];
            part.push(tune_note(one16, ONE_LEN, midi));
            midi
        }
    };
    let Some(&first) = steps.first() else {
        part.sort_by_key(|n| n.s);
        return Ok(());
    };
    let before = part.iter().filter(|n| n.s < first).max_by_key(|n| n.s).map(|n| n.midi);
    part.retain(|n| n.s < first || n.s >= one16);
    for n in part.iter_mut().filter(|n| n.s < first) {
        n.len = n.len.min(first - n.s);
    }
    let k = steps.len();
    let pitches: Vec<i32> = if sheet.kit().is_some() {
        vec![sheet.centre; k]
    } else {
        let scale = scale_in(sheet, harmony);
        let at = (0..scale.len())
            .min_by_key(|&i| ((scale[i] - target).abs(), scale[i]))
            .unwrap_or(0);
        let below = at >= k;
        let above = at + k < scale.len();
        let up = (before.is_none_or(|b| b <= target) && below) || !above;
        (0..k)
            .map(|i| {
                let d = k - i;
                let j = if up {
                    at.saturating_sub(d)
                } else {
                    (at + d).min(scale.len().saturating_sub(1))
                };
                scale.get(j).copied().unwrap_or(target)
            })
            .collect()
    };
    for (&s, midi) in steps.iter().zip(pitches) {
        part.push(tune_note(s, STEP_LEN.min(one16 - s), midi));
    }
    part.sort_by_key(|n| n.s);
    Ok(())
}

/// `notes` (another instrument's) played on `sheet`'s instrument: moved by whole octaves so they sit around its
/// middle, each note still out of its tune range folded in by octaves; played plainly at the same strength, length
/// and level (another instrument's techniques are its own).
fn moved_into(notes: &[WrittenNote], sheet: &Idiom) -> Vec<WrittenNote> {
    if notes.is_empty() {
        return Vec::new();
    }
    let mean = notes.iter().map(|n| n.play.midi).sum::<f64>() / notes.len() as f64;
    let shift = 12.0 * ((f64::from(sheet.centre) - mean) / 12.0).round();
    let (lo, hi) = (f64::from(sheet.tune.0), f64::from(sheet.tune.1));
    notes
        .iter()
        .map(|n| {
            let mut midi = if sheet.kit().is_some() {
                f64::from(sheet.centre)
            } else {
                n.play.midi.round() + shift
            };
            while midi < lo && midi + 12.0 <= hi {
                midi += 12.0;
            }
            while midi > hi && midi - 12.0 >= lo {
                midi -= 12.0;
            }
            WrittenNote {
                play: Play {
                    accent: n.play.accent,
                    ..Play::plain(midi, n.play.dur, n.play.vel)
                },
                showy: false,
                ..n.clone()
            }
        })
        .collect()
}

/// Whether `lineup` (sides and instruments, see [`write_dive_turns`]) is a Free For All's: one side a fighter, three
/// or more, where two sides are 0 and 1 alone.
fn free_for_all(lineup: &[(u8, u8)]) -> bool {
    lineup.iter().any(|f| f.0 > 1)
}

/// A note's place in the opening bar: the sixteenth it is written on and where it sounds, sixteenths.
type Slot = (i64, f64);

/// Written sixteenths paired with where they sound ([`retime`]'s knots), in order.
type Knots = Vec<(f64, f64)>;

/// Where the opening bar's fighters' notes are written and where they sound, sixteenths: `(written, sounding)` for
/// each of `n` fighters in the opening's order, then VS's and the coin's. Up to six fighters each sounds where it is
/// written (on eighths up to three, sixteenths up to six); seven or eight are written one a sixteenth from 0, VS and
/// the coin after them, and sound spread evenly over the [`VS_AT`] sixteenths before VS, VS and the coin in their
/// places.
fn opening_slots(n: usize) -> (Vec<Slot>, Slot, Slot) {
    let step: i64 = if n <= 3 { 2 } else { 1 };
    if n as i64 * step <= VS_AT {
        let fighters = (0..n as i64).map(|i| (i * step, (i * step) as f64)).collect();
        return (fighters, (VS_AT, VS_AT as f64), (COIN_AT, COIN_AT as f64));
    }
    let fighters = (0..n as i64).map(|i| (i, i as f64 * VS_AT as f64 / n as f64)).collect();
    let vs = n as i64;
    (fighters, (vs, VS_AT as f64), (vs + COIN_AT - VS_AT, COIN_AT as f64))
}

/// Instrument `v`'s notes of the opening bar (OP1), under the line-up card, and where they are moved to sound
/// ([`retime`]'s knots, written sixteenth to sounding sixteenth; none when every note sounds where it is written).
///
/// Two sides: one note per fighter of the instrument, each fighter's where its place in `lineup` comes
/// ([`opening_slots`]), held up to the next fighter's, rising through the chord from the tone nearest the
/// instrument's middle; VS on that tone on [`VS_AT`]; and, for the opener's instrument, the coin on that tone as it
/// lands ([`COIN_AT`]). The card shows every fighter, VS and the tossed coin from its first frame, so the notes are
/// heard in the card's order up to VS, the coin as it lands.
///
/// A Free For All: the card shows every fighter from its first frame as a numbered list in drawn turn order, with no
/// VS and no coin, so its opening is the fighters' notes alone in that order, read down the list, the last held up
/// to where VS would be.
///
/// A kit strikes its middle piece.
fn opening(
    v: u8,
    lineup: &[(u8, u8)],
    opener: Option<u8>,
    sheet: &Idiom,
    harmony: &Harmony,
    s16: f64,
) -> Result<(Vec<Note>, Knots), ContentError> {
    let (slots, vs_at, coin_at) = opening_slots(lineup.len());
    let mut knots: Knots = slots
        .iter()
        .chain([&vs_at, &coin_at])
        .map(|&(w, at)| (w as f64, at))
        .collect();
    if knots.iter().all(|&(w, at)| (w - at).abs() < 1e-9) {
        knots.clear();
    }
    let end = |i: usize| slots.get(i + 1).map_or(vs_at.0, |s| s.0);
    let tones = tones_at(0, sheet, harmony, s16)?;
    let h = home(&tones, sheet);
    let mut out = Vec::new();
    for (i, _) in lineup.iter().enumerate().filter(|(_, f)| f.1 == v) {
        let midi = tones[(h + out.len()) % tones.len()];
        let mut n = tune_note(slots[i].0, (end(i) - slots[i].0).max(1), midi);
        n.first = out.is_empty();
        out.push(n);
    }
    if free_for_all(lineup) {
        if let Some(n) = out.last_mut() {
            n.last = true;
        }
        return Ok((out, knots));
    }
    let tones = tones_at(VS_AT, sheet, harmony, s16)?;
    let mut vs = tune_note(vs_at.0, OPENING_LEN, tones[home(&tones, sheet)]);
    vs.first = out.is_empty();
    vs.last = opener != Some(v);
    out.push(vs);
    if opener == Some(v) {
        let tones = tones_at(COIN_AT, sheet, harmony, s16)?;
        let mut coin = tune_note(coin_at.0, OPENING_LEN, tones[home(&tones, sheet)]);
        coin.last = true;
        out.push(coin);
    }
    Ok((out, knots))
}

/// Moves the performed `notes` from where they were written to where they sound: `knots` pairs a written sixteenth
/// with its sounding one, in order (none: they stay). A note between two knots moves in proportion between them,
/// its length shortened as the span is; before the first or after the last it moves as that knot does.
fn retime(notes: &mut [WrittenNote], knots: &[(f64, f64)], clock: &Clock) {
    let Some(&first) = knots.first() else {
        return;
    };
    let at = |s: f64| (clock.swung)(s) * clock.s16;
    let points: Vec<(f64, f64)> = knots.iter().map(|&(w, s)| (at(w), at(s))).collect();
    for n in notes {
        let i = points.partition_point(|p| p.0 <= n.t + 1e-9);
        let (t, k) = match (i.checked_sub(1).map(|j| points[j]), points.get(i)) {
            (Some(a), Some(b)) if b.0 > a.0 => {
                let k = (b.1 - a.1) / (b.0 - a.0);
                (a.1 + (n.t - a.0) * k, k.min(1.0))
            }
            (Some(a), _) => (n.t + a.1 - a.0, 1.0),
            (None, _) => (n.t + at(first.1) - at(first.0), 1.0),
        };
        n.t = t;
        n.cap *= k;
        n.play.dur *= k;
    }
}

/// A round winner's sting (RB2) from `t` (beat 3 of its round card's first bar): three notes on beats 3 and 4
/// ([`STING`]), climbing the chord from the tone nearest the instrument's middle. A kit strikes its middle piece.
fn sting(t: f64, sheet: &Idiom, harmony: &Harmony, s16: f64) -> Result<Vec<Note>, ContentError> {
    let s0 = (t / s16).round() as i64;
    let tones = tones_at(s0, sheet, harmony, s16)?;
    let h = home(&tones, sheet);
    let top = tones.len() - 1;
    Ok(STING
        .iter()
        .enumerate()
        .map(|(i, &(at, len))| {
            let mut n = tune_note(s0 + at, len, tones[(h + i).min(top)]);
            n.first = i == 0;
            n.last = i + 1 == STING.len();
            n
        })
        .collect())
}
