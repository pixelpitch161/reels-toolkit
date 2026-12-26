//! Stage Dive's written music (design `docs/studio/2026-12-23-stage-dive-full-health-design.md` section 7): what every
//! instrument of the fight plays over the band, from the opening to the victory.
//!
//! - **the fight** has one tune ([`tune`]), a bar a turn, and only the fighter whose turn it is plays it, on its own
//!   instrument: a short note on each of its steps, the landing with its hit, its follow-up hits after that
//!   ([`turns`]). The tune goes on from turn to turn, whoever plays it. No instrument plays the same bar twice: when the
//!   tune comes round again its bar is varied;
//! - **the technique** is the performer's ([`performer`]), at each turn's place on the ramp ([`DiveTurn::ramp`]); the
//!   last turns before the last knock-out play cooler riffs ([`turns::cool`]), never more notes and never higher ones;
//! - **the opening** bar under the line-up card ([`opening`]): each fighter one note, the side that starts first, then
//!   VS by every instrument, then the starter's note as the coin lands on the card; a Free For All's card shows its
//!   fighters in turn order without VS and a coin, so its opening is their notes alone;
//! - **the victory**: two bars by every instrument of the winners still standing, together.
//!
//! A note on a step or a hit sounds exactly when the record has it; the light notes between them swing with the band. A
//! falling fighter's note is the score's ([`bf_sound::music::dive::fall_note`]), and the band plays every hit.

mod tune;
mod turns;

use std::collections::{BTreeMap, BTreeSet};

use bf_core::harmony::Harmony;
use bf_dive::clock::VICTORY;
use bf_sound::music::MusicCtx;
use bf_sound::music::bar::SEAM_IN;
use bf_sound::music::dive::{DiveScore, DiveTurn, HUSH, Walk};
use bf_sound::music::written::{Written, WrittenNote, WrittenPart};
use bf_sound::voice::engine2::play::Play;

use self::tune::Tune;
use self::turns::{Place, Placed, Role};
use super::fight_map::{FightMap, Grade, Hit};
use super::guide::{self, Guide};
use super::idiom::{self, Backing, Idiom, Way};
use super::performer::{self, Clock};
use super::plan::{Phrase, SongPlan};
use super::turns::together;
use super::writer::{self, Brief, Kind, Note};
use crate::composed_parts;
use crate::error::ContentError;
use crate::personality::{Ornament, personality};

/// The sixteenth of the opening bar where every instrument plays VS: after the last fighter's note, before the coin
/// lands. The fighters' notes come before it: on eighths up to three fighters, on sixteenths up to six, and spread
/// evenly over its six sixteenths with seven or eight (squads of 4 v 3 or 4 v 4), one note each.
pub const VS_AT: i64 = 6;

/// The sixteenth of the opening bar where the coin lands on the line-up card (`bf_picture`'s `COIN_LANDS`, two
/// beats), and the opener's instrument plays it.
pub const COIN_AT: i64 = 8;

/// How long VS and the coin are held, sixteenths.
const OPENING_LEN: i64 = 2;

/// How many sixteenths later the performer is told a turn's notes are: its walk and its hit are then in one bar, the
/// bar its big beat starts ([`DiveTurn::bar`]), and so are its colours.
const SHIFT: i64 = 12;

/// The damage a hit is written with: every hit is a usual one, and one that plays on less.
const DAMAGE: (f64, f64) = (10.0, 5.0);

/// How many variations of a bar are tried before an instrument plays one again.
const VARIATIONS: usize = 32;

/// Composer 2 for a Stage Dive: writes every instrument of `score.voices` (see the module notes) and hands the build
/// the written score ([`MusicCtx::written`]), each instrument's part under its roster name.
///
/// `swung` is the band's swing: where a note written on a sixteenth of the song sounds, in sixteenths.
///
/// # Errors
/// An instrument has no idiom sheet, or a chord of the match's harmony has no tones in an instrument's range.
pub fn write_dive_turns(
    theme: &str,
    ctx: &mut MusicCtx,
    score: &DiveScore,
    swung: &dyn Fn(f64) -> f64,
) -> Result<(), ContentError> {
    let ff = ctx.ff;
    let sheets = sheets_of(&score.voices)?;
    let s16 = ctx.show.grid.s16;
    let guide = guide::guide_of(theme);
    let clock = Clock { s16, swung };
    let harmony = &ctx.harmony;
    let seed = ff.music.music_seed;
    let busy = |v: usize| ff.music.tuning.get(&score.voices[v]).map_or(0, |t| t.busy);
    let tune = Tune::new(theme, seed, harmony, guide, &sheets);
    let turns = write_fight(&tune, score, &sheets, harmony, s16, &busy)?;
    let parts = parts_of(turns, score, &sheets, harmony, s16)?;

    let winners: Vec<usize> = score.winners.iter().map(|w| usize::from(w.0)).collect();
    let opener = score.lineup.first().map(|f| f.1);
    let mut lead_solo = Vec::new();
    if let Some(&v) = winners.first() {
        let (map, plan) = song(&[], v, score, ctx.show.grid.t_fight, s16);
        let brief = Brief {
            map: &map,
            plan: &plan,
            harmony,
            guide,
            sheets: [Some(sheets[v]), None],
            people: [personality(&score.voices[v]), None],
            lines: [None, None],
            bass: None,
            lean: composed_parts::style_of(ff.music.melody_style.as_deref()),
            seed: seed.wrapping_add(v as u64),
            busy: [busy(v), 0],
            backing: [None, None],
        };
        let solo = writer::write_solo(&brief, 0, score.victory as i64 * 16, VICTORY.0 as usize);
        lead_solo = performer::perform_solo(&solo, sheets[v], guide, &clock);
    }
    let mut written = Written::default();
    for (v, &sheet) in sheets.iter().enumerate() {
        let name = &score.voices[v];
        let (opening, knots) = opening(v as u8, &score.lineup, opener, sheet, harmony, s16)?;
        let mut all = performer::perform_alone(&opening, sheet, guide, &clock, 0.0, None);
        retime(&mut all, &knots, &clock);
        // nothing starts on sample 0, where the video loops
        for n in &mut all {
            n.t = n.t.max(SEAM_IN);
        }
        let (map, plan) = song(&parts[v], v, score, ctx.show.grid.t_fight, s16);
        let take = performer::Take {
            seed,
            showy: ff.music.tuning.get(name).map_or(0, |t| t.showy),
            hits_db: 0.0,
            bold: false,
        };
        let graces = guide.grace && personality(name).is_some_and(|p| p.ornament == Ornament::Grace);
        all.extend(perform(
            &parts[v], &map, &plan, sheet, guide, harmony, &clock, take, graces,
        ));
        all.sort_by(|a, b| a.t.total_cmp(&b.t));
        let solo = match score.winners.iter().find(|w| usize::from(w.0) == v) {
            Some(&(_, players)) => {
                let mut solo = if winners.first() == Some(&v) {
                    lead_solo.clone()
                } else {
                    moved_into(&lead_solo, sheet)
                };
                let span = (f64::NEG_INFINITY, f64::INFINITY);
                together(&mut solo, usize::from(players), span, harmony, sheet)?;
                solo
            }
            None => Vec::new(),
        };
        let part = WrittenPart {
            notes: all,
            solo,
            // a drum's strokes keep the balance its voice has
            own_levels: sheet.kit().is_some(),
        };
        written.parts.insert(name.clone(), part);
    }
    ctx.written = Some(written);
    Ok(())
}

/// The idiom sheets of the instruments `voices`.
///
/// # Errors
/// One has none.
fn sheets_of(voices: &[String]) -> Result<Vec<&'static Idiom>, ContentError> {
    voices
        .iter()
        .map(|name| {
            idiom::sheet(name).ok_or_else(|| {
                ContentError::Sound(format!(
                    "{name} has no idiom sheet, so Composer 2 cannot write its Stage Dive turns"
                ))
            })
        })
        .collect()
}

/// The chord tones of song bar `bar` in `sheet`'s tune range, low to high (none for a kit).
fn chord_in(sheet: &Idiom, harmony: &Harmony, bar: usize) -> Result<Vec<i32>, ContentError> {
    if sheet.kit().is_some() {
        return Ok(Vec::new());
    }
    let chord = &harmony.chords[bar.min(harmony.chords.len() - 1)];
    harmony
        .chord_tones(sheet.tune.0, sheet.tune.1, chord)
        .map_err(|e| ContentError::Sound(format!("the {}: {e}", sheet.name)))
}

/// The sixteenth turn `t` is first heard on: its first step or hit, else its pickup.
fn sets_off(t: &DiveTurn, s16: f64) -> i64 {
    let big = t.bar as i64 * 16;
    let first = t.steps.iter().chain(&t.hits).copied().fold(f64::INFINITY, f64::min);
    let first = if first.is_finite() {
        (first / s16).round() as i64
    } else {
        big
    };
    if first < big { first } else { big - 6 }
}

/// Every turn's notes, in the turns' order. `busy` is each instrument's "How busy" tuning: how many light notes it plays
/// between its steps.
fn write_fight(
    tune: &Tune,
    score: &DiveScore,
    sheets: &[&'static Idiom],
    harmony: &Harmony,
    s16: f64,
    busy: &dyn Fn(usize) -> i32,
) -> Result<Vec<Vec<Placed>>, ContentError> {
    let turns = &score.turns;
    let mut heard: BTreeSet<(u8, Vec<(i64, i32)>)> = BTreeSet::new();
    let mut out: Vec<Vec<Placed>> = Vec::with_capacity(turns.len());
    for (i, turn) in turns.iter().enumerate() {
        let v = usize::from(turn.voice);
        let sheet = sheets[v];
        let tones = chord_in(sheet, harmony, turn.bar)?;
        let next = turns.get(i + 1).map_or(turn.bar as i64 * 16 + 16, |n| sets_off(n, s16));
        // one light note is enough where the beats are quick
        let quick = 4.0 * s16 < 0.4;
        let light = match busy(v) {
            ..0 => 0,
            0 => 2 - usize::from(quick),
            _ => 3 - usize::from(quick),
        };
        let mut notes = Vec::new();
        for vary in 0..VARIATIONS {
            let mut bar = tune.bar(turn.bar, vary);
            if sheet.kit().is_none() {
                bar = tune::fit(&bar, sheet);
                if turn.cool {
                    bar = turns::cool(&bar, turns.len() - i + vary, sheet);
                }
            }
            notes = turns::write(&Place {
                turn,
                bar,
                tones: &tones,
                sheet,
                s16,
                next,
                stop: score.ko / s16,
                light,
                vary,
            });
            // the bar is the way to the landing: what a hit plays on after it is its own
            let to_the_landing = notes.iter().map(|n| (n.slot - turn.bar as i64 * 16, n.midi));
            let line = to_the_landing.filter(|n| n.0 <= 0).collect();
            if heard.insert((turn.voice, line)) {
                break;
            }
        }
        out.push(notes);
    }
    // where the band holds its breath before a hit, its fighter does too: no pickup, and nothing rings on
    for (turn, _) in turns.iter().zip(score.walks()).filter(|(_, w)| *w == Walk::Hushes) {
        let to = turn.bar as i64 * 16;
        let from = to - (HUSH * 4.0) as i64;
        for notes in &mut out {
            notes.retain(|n| !(from..to).contains(&n.slot) || matches!(n.role, Role::Step | Role::Lead));
            for n in notes.iter_mut().filter(|n| n.slot < from) {
                n.len = n.len.min((from - n.slot).max(1));
            }
        }
    }
    // what plays on under the next fighter's walk does not grind with it
    for i in 1..out.len() {
        let (done, rest) = out.split_at_mut(i);
        let walk = &rest[0];
        let tones = chord_in(sheets[usize::from(turns[i - 1].voice)], harmony, turns[i - 1].bar)?;
        let at = |s: i64| {
            walk.iter()
                .find(|n| (n.slot..n.slot + n.len).contains(&s))
                .map(|n| n.midi)
        };
        turns::clear(&mut done[i - 1], &tones, &at);
    }
    Ok(out)
}

/// Every instrument's part of the fight, in time order, from the turns' notes `fight`: a drum's on its pieces, what
/// hits by itself as a low note of the chord, and one note at a time.
fn parts_of(
    fight: Vec<Vec<Placed>>,
    score: &DiveScore,
    sheets: &[&'static Idiom],
    harmony: &Harmony,
    s16: f64,
) -> Result<Vec<Vec<Placed>>, ContentError> {
    let mut parts: Vec<Vec<Placed>> = vec![Vec::new(); sheets.len()];
    let bar_of = |slot: i64| {
        usize::try_from(slot.div_euclid(16))
            .unwrap_or(0)
            .min(harmony.chords.len() - 1)
    };
    for (notes, turn) in fight.into_iter().zip(&score.turns) {
        let v = usize::from(turn.voice);
        let mut notes = notes;
        if let Some(kit) = sheets[v].kit() {
            let land = notes
                .iter()
                .find(|n| matches!(n.role, Role::Land | Role::Answer))
                .map_or(60, |n| n.midi);
            for n in &mut notes {
                let chord = &harmony.chords[bar_of(n.slot)];
                let root = harmony.root_above(chord, sheets[v].back.0).unwrap_or(sheets[v].centre);
                n.midi = turns::piece(kit, n.role, n.midi, land, root);
            }
        }
        parts[v].extend(notes);
    }
    for &(t, voice) in score.booms.iter().filter(|b| b.0 <= score.ko + 1e-6) {
        let sheet = sheets[usize::from(voice)];
        let slot = (t / s16).round() as i64;
        let tones = chord_in(sheet, harmony, bar_of(slot))?;
        let low = tones
            .iter()
            .copied()
            .min_by_key(|&m| ((m - (sheet.centre - 5)).abs(), m));
        let chord = &harmony.chords[bar_of(slot)];
        let root = harmony.root_above(chord, sheet.back.0).unwrap_or(sheet.centre);
        let midi = match (sheet.kit(), low) {
            (Some(kit), _) => turns::piece(kit, Role::Boom, 0, 12, root),
            (None, Some(m)) => m,
            (None, None) => sheet.centre,
        };
        parts[usize::from(voice)].push(Placed {
            slot,
            at: Some(t / s16),
            len: 4,
            midi,
            role: Role::Boom,
            hit: Some(Grade::Plain),
            first: false,
            last: false,
        });
    }
    let ko = score.ko / s16;
    for (part, sheet) in parts.iter_mut().zip(sheets) {
        one_at_a_time(part, turns::gap(sheet, s16));
        // the last hit of all is as hard as its instrument plays
        if let Some(n) = part.last_mut()
            && n.hit.is_some()
            && n.at.is_some_and(|at| (at - ko).abs() < 0.3)
        {
            n.hit = Some(Grade::Heavy);
            n.role = Role::Land;
        }
    }
    Ok(parts)
}

/// Leaves one note at a time in `part`, `gap` sixteenths from one to the next at least: where two fighters of one
/// instrument, or a turn and something that hits by itself, want the same moment, the one that matters more stays
/// ([`Role`]), struck as a hit if either was.
fn one_at_a_time(part: &mut Vec<Placed>, gap: i64) {
    part.sort_by_key(|n| (n.slot, n.role));
    let mut out: Vec<Placed> = Vec::with_capacity(part.len());
    for n in part.drain(..) {
        match out.last_mut().filter(|p| n.slot - p.slot < gap) {
            Some(p) if n.role > p.role => {
                let hit = p.hit.filter(|_| p.slot == n.slot);
                *p = Placed {
                    hit: n.hit.or(hit),
                    ..n
                };
            }
            Some(p) => {
                if p.slot == n.slot {
                    p.hit = p.hit.or(n.hit);
                }
            }
            None => out.push(n),
        }
    }
    for i in 1..out.len() {
        let room = out[i].slot - out[i - 1].slot;
        out[i - 1].len = out[i - 1].len.min(room);
    }
    *part = out;
}

/// The song of instrument `v` as the performer reads it, [`SHIFT`] sixteenths late: its hits, and its turns with the
/// tune at their places on the ramp.
fn song(part: &[Placed], v: usize, score: &DiveScore, t_fight: f64, s16: f64) -> (FightMap, SongPlan) {
    let hits: Vec<Hit> = part
        .iter()
        .filter_map(|n| {
            let t = n.at.unwrap_or(n.slot as f64) * s16;
            n.hit.map(|grade| Hit {
                t,
                s16: n.slot + SHIFT,
                damage: if n.role == Role::Follow { DAMAGE.1 } else { DAMAGE.0 },
                special: false,
                grade,
                ko: grade == Grade::Heavy && (t - score.ko).abs() < 0.3 * s16,
            })
        })
        .collect();
    let first = score.turns.first().map_or(1, |t| t.bar);
    let last = score.turns.last().map_or(first, |t| t.bar);
    let mut ramps = vec![0.0; score.n_bars.max(last) + 2];
    let mut phrases = Vec::new();
    for t in &score.turns {
        // (what plays on into the next fighter's bar is played as its own)
        for r in ramps.iter_mut().skip(t.bar) {
            *r = t.ramp.clamp(0.0, 1.0);
        }
        phrases.push(Phrase {
            bar: t.bar,
            bars: 1,
            tune: usize::from(usize::from(t.voice) != v),
        });
    }
    let end16 = (score.ko / s16).floor() as i64 + SHIFT;
    let map = FightMap {
        t_fight,
        t_end: score.ko,
        s16,
        fight16: first as i64 * 16,
        end16,
        hits: [hits, Vec::new()],
        lights: [Vec::new(), Vec::new()],
        moves: [Vec::new(), Vec::new()],
    };
    let plan = SongPlan {
        fight_bar: first,
        end_bar: last.max(first),
        fight16: first as i64 * 16,
        end16,
        phrases,
        middle: None,
        turn_ramps: ramps,
    };
    (map, plan)
}

/// How far over or under its instrument's usual level a note is, dB: the steps and the hit carry the tune (a step's
/// short note a little louder, to be heard as well as a held one), what lies between or comes after stands back.
fn stand(role: Role) -> f64 {
    match role {
        Role::Step | Role::Lead => 1.0,
        Role::Land => 0.0,
        Role::Pickup => 0.5,
        Role::Boom => -1.0,
        Role::Follow => -1.5,
        Role::RunOn => -2.0,
        Role::Between => -3.0,
        Role::Answer => -4.0,
    }
}

/// How hard a drum strikes a note, 0 to 1.
fn stroke(role: Role) -> f64 {
    match role {
        Role::Lead | Role::Land => 0.9,
        Role::Boom => 0.85,
        Role::Step | Role::Pickup | Role::Follow => 0.75,
        Role::RunOn => 0.6,
        Role::Between | Role::Answer => 0.5,
    }
}

/// The part `part` as its instrument plays it, every note of a step or a hit on its very moment. `graces`: the
/// instrument likes a grace note before a landing, and the theme allows it.
#[allow(clippy::too_many_arguments)]
fn perform(
    part: &[Placed],
    map: &FightMap,
    plan: &SongPlan,
    sheet: &Idiom,
    guide: &'static Guide,
    harmony: &Harmony,
    clock: &Clock,
    take: performer::Take,
    graces: bool,
) -> Vec<WrittenNote> {
    let exact: BTreeMap<i64, f64> = part.iter().filter_map(|n| Some((n.slot + SHIFT, n.at?))).collect();
    let swung = |s: f64| {
        let own = exact.get(&(s.round() as i64)).copied();
        own.unwrap_or_else(|| (clock.swung)(s - SHIFT as f64))
    };
    let late = Clock {
        s16: clock.s16,
        swung: &swung,
    };
    let kit = sheet.kit().is_some();
    let rolls = sheet.uses().any(|(_, u)| u.way == Way::Roll) || sheet.heavy_hit.contains(&Way::Roll);
    let most = match sheet.backing {
        Backing::Chords { voices, .. } => usize::from(voices).saturating_sub(1).max(1),
        _ => 2,
    };
    let mut landings = 0;
    let notes: Vec<Note> = part
        .iter()
        .enumerate()
        .map(|(i, n)| {
            let light = matches!(n.role, Role::Between | Role::Answer);
            let chord = &harmony.chords[(n.slot.div_euclid(16).max(0) as usize).min(harmony.chords.len() - 1)];
            let lands = n.role == Role::Land;
            landings += usize::from(lands);
            let room = i.checked_sub(1).is_none_or(|j| n.slot - part[j].slot >= 3);
            let over = writer::scale_over(harmony, chord, 0, 127);
            Note {
                s: n.slot + SHIFT,
                len: n.len,
                midi: n.midi,
                kind: Kind::Tune,
                hit: n.hit,
                damage: match (n.hit, n.role) {
                    (None, _) => 0.0,
                    (_, Role::Follow) => DAMAGE.1,
                    _ => DAMAGE.0,
                },
                first: n.first,
                last: n.last,
                // a landing is where a turn's special way of playing belongs
                peak: lands,
                grace: (graces && lands && room && landings % 2 == 0 && !kit)
                    .then(|| tune::along(&over, n.midi, -1))
                    .filter(|m| *m >= sheet.tune.0),
                with: if rolls && !light {
                    under(n.midi, chord, harmony, sheet, most)
                } else {
                    Vec::new()
                },
                strength: if kit {
                    Some(stroke(n.role))
                } else {
                    light.then_some(performer::STRENGTHS[0])
                },
                tap: None,
            }
        })
        .collect();
    let mut played = performer::perform(&notes, 0, map, plan, sheet, guide, &late, take);
    // each played note stands where the note it belongs to does; a grace note or a rolled chord comes just before its
    // own
    let times: Vec<f64> = notes.iter().map(|n| late.at(n.s)).collect();
    let mut i = 0;
    for p in &mut played {
        while i + 1 < times.len() && p.t >= times[i + 1] - (0.5 * (times[i + 1] - times[i])).min(0.1) {
            i += 1;
        }
        if let Some(n) = part.get(i) {
            p.db += stand(n.role);
        }
    }
    played
}

/// The notes of `chord` a rolled chord may put under the tune note `midi`: up to `most`, a third apart or more.
fn under(midi: i32, chord: &str, harmony: &Harmony, sheet: &Idiom, most: usize) -> Vec<i32> {
    let lo = sheet.back.0.min(sheet.tune.0).max(midi - 16);
    let tones = harmony.chord_tones(lo, midi - 3, chord).unwrap_or_default();
    let mut with = Vec::new();
    let mut above = midi;
    for m in tones.into_iter().rev() {
        if with.len() < most && above - m >= 3 {
            with.push(m);
            above = m;
        }
    }
    with.reverse();
    with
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
