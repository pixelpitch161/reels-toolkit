//! Composer 2 (design `docs/studio/2026-12-02-composer-2-design.md`): the Composed arrangement's composer. It reads
//! the whole recorded fight first and then writes both fighters' parts together, in five steps:
//!
//! 1. [`fight_map`]: the fight on the song's sixteenths (hits, heavy hits, light moments, special moves, the K.O.);
//! 2. [`plan`]: the song plan (the ramp, who has the tune in which bars, the middle section), steered by the
//!    theme family's style [`guide`];
//! 3. the writer: two parts of notes, written together;
//! 4. the performer: how each note is played, from the instrument's idiom sheet;
//! 5. the player (`bf_sound::music::player`): one player for every fighter.
//!
//! The Classic arrangement reads none of this. A Bar Fight's turns are written by [`turns`] with the same plan,
//! writer and performer, one side's tune at a time.

pub mod dive;
pub mod fight_map;
pub mod guide;
pub mod idiom;
pub mod performer;
pub mod plan;
pub mod strikes;
pub mod turns;
pub mod writer;

use bf_core::fightfile::FightFile;
use bf_core::py::round_half_even;
use bf_core::show::Show;
use bf_sound::music::written::{Written, WrittenPart};
use bf_sound::music::{ComposedPart, MusicCtx};

use self::fight_map::{FightMap, Grade, Reads};
use self::idiom::Idiom;
use self::performer::Clock;
use self::plan::SongPlan;
use self::writer::{Brief, Kind, Line, Note};
use crate::composed_parts;
use crate::composer::PER_BAR;
use crate::error::ContentError;
use crate::fighters::piano;
use crate::personality::personality;

/// The longest victory solo the composer writes, bars.
const SOLO_BARS: usize = 4;

/// How many bars a winner's written solo waits, because the winner has notes of its own there: TROMBONE's second form is
/// still on the last of its four sad notes (`fighters/trombone/artist_sound.rs`), MARIMBA's has yet to be struck itself
/// (`fighters/marimba/party_sound.rs`).
fn solo_waits(name: &str, form: i64, show: &Show) -> usize {
    match (name, form) {
        ("TROMBONE", 2) => 1,
        ("MARIMBA", 2) => crate::fighters::marimba::party_sound::solo_waits(show),
        _ => 0,
    }
}

/// PIANO's second form plays a tune everybody knows, over the chords that tune has
/// (`fighters/piano/sound/form2.rs`): they go into the fight's, a bar at a time. No other fight has any.
fn own_chords(ctx: &mut MusicCtx) -> Result<(), ContentError> {
    for k in 0..2 {
        if ctx.show.names[k] != "PIANO" {
            continue;
        }
        for (bar, chord) in piano::sound::own_chords(ctx.rec, &ctx.harmony, &ctx.show.grid, k) {
            ctx.harmony
                .set_chords(bar, &[chord])
                .map_err(|e| ContentError::Sound(format!("the PIANO's own chords: {e}")))?;
        }
    }
    Ok(())
}

/// The idiom sheet fighter `name` is written from in a fight of `ff`: its instrument's, unless the fight file pins
/// the fighter (it then keeps the fight file's own line and solo) or the instrument has no sheet yet.
pub fn sheet_of(ff: &FightFile, name: &str) -> Option<&'static Idiom> {
    if ff.music.pinned.iter().any(|p| p == name) {
        return None;
    }
    idiom::sheet(name)
}

/// A written part as a whole-song line (`PER_BAR` notes a bar, `None` holding the note before): what a special-move
/// sound that reads the fighter's line reads of the written tune.
fn as_line(notes: &[Note], n_bars: usize) -> Vec<Option<i32>> {
    let per = 16 / PER_BAR as i64;
    let mut song = vec![None; n_bars * PER_BAR];
    for n in notes {
        // the note sounding on each slot it covers, the slot it starts in first
        let (a, z) = (n.s.div_euclid(per), (n.s + n.len - 1).div_euclid(per));
        for slot in a..=z {
            if let Some(cell) = usize::try_from(slot).ok().and_then(|i| song.get_mut(i))
                && (cell.is_none() || slot == a)
            {
                *cell = Some(n.midi);
            }
        }
    }
    // a line holds: only a change of note is written
    let mut last = None;
    for cell in &mut song {
        if cell.is_some() && *cell == last {
            *cell = None;
        } else if cell.is_some() {
            last = *cell;
        }
    }
    song
}

/// Composer 2 for `ctx`'s fight under theme `theme`: reads the fight, plans the song, writes both fighters' parts
/// together, decides how each note is played and hands the build the written score ([`MusicCtx::written`]).
///
/// A fighter the composer writes (one with an idiom sheet that the fight file does not pin) gets its part from
/// FIGHT! to the K.O. and, if it wins, its victory solo; its line in [`MusicCtx::composed`] is the written tune,
/// for what reads a fighter's line. A pinned fighter plays the fight file's line as written, and the written part
/// keeps clear of that line. The middle section goes into the fight's chords when both are written. With no
/// fighter to write, nothing changes.
///
/// `swung` is the band's swing: where a note written on a sixteenth of the song sounds, in sixteenths.
///
/// # Errors
/// The middle section's chords do not fit the fight's harmony.
pub fn write_score(theme: &str, ctx: &mut MusicCtx, swung: &dyn Fn(f64) -> f64) -> Result<(), ContentError> {
    let ff = ctx.ff;
    let names = ctx.show.names.clone();
    let sheets: [Option<&'static Idiom>; 2] = [0, 1].map(|k| sheet_of(ff, &names[k]));
    if sheets.iter().all(Option::is_none) {
        return own_chords(ctx);
    }
    let grid = ctx.show.grid.clone();
    let reads: [Reads; 2] = [0, 1].map(|k| idiom::sheet(&names[k]).map_or(Reads::ANY, |s| s.reads));
    let map = FightMap::read(ctx.rec, ctx.show, [&reads[0], &reads[1]]);
    let guide = guide::guide_of(theme);
    let both = sheets.iter().all(Option::is_some);
    // the fighter that lands the first hit has the first phrase; a fight with one written fighter gives it to that one
    let first = match (sheets[0].is_some(), sheets[1].is_some()) {
        (true, false) => 0,
        (false, true) => 1,
        _ => map.first().unwrap_or(0),
    };
    let mut plan = SongPlan::new(&map, &ctx.harmony, guide, first, both);
    for k in (0..2).filter(|&k| names[k] == "PIANO" && both) {
        // (where its second form plays its own tune, that is the tune, and the other one's part is under it)
        plan.give(k, &piano::sound::own_bars(ctx.rec, &grid, k), guide.phrase_bars);
    }
    if let Some(m) = &plan.middle {
        ctx.harmony
            .set_chords(m.bar, &m.chords)
            .map_err(|e| ContentError::Sound(format!("the middle section: {e}")))?;
    }
    own_chords(ctx)?;
    let (win, t_solo) = (ctx.show.win, ctx.show.t_solo);
    // (each written fighter's side, its part and, for a pitched one, its line)
    type Made = Vec<(usize, WrittenPart, Option<ComposedPart>)>;
    let (made, band_bass): (Made, Vec<bool>) = {
        // what a fighter the composer does not write will sound: its line (the fight file's, else the kit's
        // sketch), if it is a pitched one
        let has = |k: usize| sheets[k].is_none() && !composed_parts::UNPITCHED.contains(&names[k].as_str());
        let line_of = |k: usize| {
            let (ctx, name, s16) = (&*ctx, &names[k], grid.s16);
            move |s: i64| ctx.line_at(name, s as f64 * s16).ok().flatten()
        };
        let (line0, line1) = (line_of(0), line_of(1));
        let lines: [Option<Line>; 2] = [has(0).then_some(&line0 as Line), has(1).then_some(&line1 as Line)];
        let brief = Brief {
            map: &map,
            plan: &plan,
            harmony: &ctx.harmony,
            guide,
            sheets,
            people: [personality(&names[0]), personality(&names[1])],
            lines,
            bass: (0..2)
                .find(|&k| sheets[k].is_some() && ff.music.roles.get(&names[k]).map(String::as_str) == Some("bass"))
                // (a drum plays its groove, whatever its role)
                .filter(|&k| sheets[k].is_some_and(|s| s.kit().is_none())),
            lean: composed_parts::style_of(ff.music.melody_style.as_deref()),
            seed: ff.music.music_seed,
            busy: [0, 1].map(|k| ff.music.tuning.get(&names[k]).map_or(0, |t| t.busy)),
            // (a pinned fighter and one without a sheet have no sheet here)
            backing: [0, 1].map(|k| {
                (ff.music.backing_hits && sheets[k].is_some()).then(|| {
                    ff.music
                        .tuning
                        .get(&names[k])
                        .map_or(bf_core::fightfile::HIT_LIMIT, |t| t.limit)
                })
            }),
        };
        let parts = writer::write_parts(&brief);
        let clock = Clock { s16: grid.s16, swung };
        let mut made = Vec::new();
        // the band's own bass rests in the bars a written fighter plays a bass line
        let mut band_bass = Vec::new();
        if parts.iter().flatten().any(|n| n.kind == Kind::Bass) {
            band_bass = vec![true; grid.n_bars];
            for n in parts.iter().flatten().filter(|n| n.kind == Kind::Bass) {
                if let Some(plays) = usize::try_from(n.s.div_euclid(16))
                    .ok()
                    .and_then(|b| band_bass.get_mut(b))
                {
                    *plays = false;
                }
            }
        }
        for k in 0..2 {
            let Some(sheet) = sheets[k] else { continue };
            let take = performer::Take {
                seed: ff.music.music_seed,
                showy: ff.music.tuning.get(&names[k]).map_or(0, |t| t.showy),
                hits_db: ff.music.tuning.get(&names[k]).map_or(0.0, |t| t.hits),
                bold: false,
            };
            let notes = performer::perform(&parts[k], k, &map, &plan, sheet, guide, &clock, take);
            // (the kit keeps its own victory solo)
            let solo = if k == win && sheet.kit().is_none_or(|kit| kit.solo) {
                let wait = solo_waits(&names[k], ctx.rec.form(k), ctx.show);
                let bar = round_half_even(t_solo / grid.bar) as i64 + wait as i64;
                let room = ((grid.t_reassemble - t_solo) / grid.bar).floor() as usize;
                let bars = if wait > 0 && room <= wait {
                    0
                } else {
                    (room - wait)
                        .clamp(1, SOLO_BARS)
                        .min(grid.n_bars.saturating_sub(bar as usize).max(1))
                };
                let written = writer::write_solo(&brief, k, bar * 16, bars);
                performer::perform_solo(&written, sheet, guide, &clock)
            } else {
                Vec::new()
            };
            let line = ComposedPart {
                song: as_line(&parts[k], grid.n_bars),
                per_bar: PER_BAR,
                solo: Vec::new(),
            };
            let part = WrittenPart {
                notes,
                solo,
                // a drum's strokes keep the balance its voice has
                own_levels: sheet.kit().is_some(),
            };
            // (a drum's part is no line: what reads the fighter's line keeps the one the build composed)
            made.push((k, part, sheet.kit().is_none().then_some(line)));
        }
        (made, band_bass)
    };
    let mut written = Written {
        band_bass,
        // a fighter that backs with chords is the band's player of its instrument
        band_rests: made
            .iter()
            .filter(|(k, ..)| sheets[*k].is_some_and(|s| s.backing.chords()))
            .map(|(k, ..)| names[*k].to_lowercase())
            .collect(),
        ..Written::default()
    };
    // the band's drummer kicks both fighters' heavy hits; the K.O. hit is the band's own
    written.kicks = map
        .hits
        .iter()
        .flatten()
        .filter(|h| h.grade == Grade::Heavy && !h.ko)
        .map(|h| h.t)
        .collect();
    written.kicks.sort_by(f64::total_cmp);
    for (k, part, line) in made {
        written.parts.insert(names[k].clone(), part);
        if let Some(line) = line {
            ctx.composed.insert(names[k].clone(), line);
        }
    }
    ctx.written = Some(written);
    Ok(())
}
