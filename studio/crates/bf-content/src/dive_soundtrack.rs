//! Stage Dive's soundtrack (design `docs/studio/2026-12-23-stage-dive-full-health-design.md` section 7): from a match and
//! its fight file to the mastered soundtrack, as [`crate::build_bar_soundtrack`] makes Bar Fight's, widened to a line-up
//! of up to eight instruments.
//!
//! The music reads a match as [`DiveSound`]: its score ([`DiveScore`]: every turn's steps and hits, what hits by itself
//! later, who goes out, the last knock-out and the victory, all read from the match's log, the steps as the picture's
//! director has them), a show whose two fighters are the music's pair (the first two different instruments in line-up
//! order, [`dive_voices`]) and whose times are the match's clock, and a recording of boxing's shape that holds only the
//! K.O. (nobody's notes take on a hurt tone in a Stage Dive). The pair are the music context's two fighters; every
//! other instrument's voice joins the theme's voices, so its notes share the build's one cache and gains, and plays on
//! a bus of its own ([`OtherVoice`]).
//!
//! The band is the theme's Composed arrangement whatever the file's arrangement says; Composer 2 writes every
//! instrument ([`composer2::dive::write_dive_turns`]); the score is music only ([`score_dive`]: no crowd, no stage
//! sounds); the levels and the master are boxing's Composed ones, every instrument [`bf_sound::polish::OVER_BAND`]
//! dB over the band from the first turn to the K.O. where the band plays ([`bf_sound::polish::Plan::others`],
//! [`bf_sound::polish::Plan::still`]), -14 LUFS.

use std::panic::{AssertUnwindSafe, catch_unwind};

use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, Game};
use bf_core::grid::Grid;
use bf_core::recording::{Array, RECORDING_FORMAT, Recording, Source};
use bf_core::show::Show;
use bf_dive::clock::{FLIGHT, VICTORY};
use bf_dive::kit::Slot;
use bf_dive::lineup::Kind;
use bf_dive::play::run;
use bf_dive::record::{Cause, How, Match, Play, Turn, What};
use bf_dive::setup::Setup;
use bf_picture::dive::director::direct;
use bf_picture::dive::geo::Geo;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::music::dive::{DiveScore, DiveTurn, Fall, Force, Hush, OtherVoice, score_dive};
use bf_sound::music::{MusicCtx, fighter_bus};
use bf_sound::polish;

use crate::error::ContentError;
use crate::registry::{name_status, roster};
use crate::soundtrack::{SoundBuild, make_parts, panic_text, player, theme_of};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2, levels_table};

/// The bar the match's music fights from: the first turn's. Bar 0 is the opening, under the line-up card.
const FIGHT_BAR: usize = 1;

/// How many turns before the last knock-out play the cool riffs, its own among them.
pub const COOL: usize = 5;

/// The ramp of the first turn, of the last one before the cool ones, and of the first cool one: the first turns play
/// plainly, the middle ones with the instruments' techniques, the last ones with their boldest.
const RAMP: (f64, f64, f64) = (0.2, 0.64, 0.8);

/// How near two moments are the same, seconds.
const SAME: f64 = 1e-6;

/// What the music reads of a Stage Dive: the show, a recording of boxing's shape holding the K.O., and the score.
#[derive(Clone, Debug)]
pub struct DiveSound {
    pub rec: Recording,
    pub show: Show,
    pub score: DiveScore,
}

impl DiveSound {
    /// The music's reading of the match `m`.
    ///
    /// # Errors
    /// The match has no K.O., its clock is not one of the video's, or every fighter plays one instrument (a mirror),
    /// which the music cannot tell apart.
    pub fn of(m: &Match) -> Result<DiveSound, ContentError> {
        let (Some(t_ko), Some(winner)) = (m.t_ko(), m.winner) else {
            return Err(ContentError::Sound(
                "the match has no K.O., so it has no soundtrack; fight another seed".to_string(),
            ));
        };
        let mut grid = Grid::with_fight_bar(m.clock.bpm, FIGHT_BAR);
        if grid.n_bars != m.clock.bars as usize || (grid.bar - m.clock.bar).abs() > 1e-9 {
            return Err(ContentError::Sound(format!(
                "the match's clock ({} bars of {:.4} s) is not a video's at its tempo ({} of {:.4} s)",
                m.clock.bars, m.clock.bar, grid.n_bars, grid.bar
            )));
        }
        let voices = dive_voices(m);
        let [a, b] = match voices.as_slice() {
            [a, b, ..] => [a.clone(), b.clone()],
            [a] if m.kind == Kind::FreeForAll => {
                return Err(ContentError::Sound(format!(
                    "every fighter of the Free For All plays the {a}, and the music cannot tell one instrument's \
                     fighters apart"
                )));
            }
            [a] => {
                return Err(ContentError::Sound(format!(
                    "both sides play the {a} (a mirror), and the music cannot tell one instrument's two sides apart"
                )));
            }
            [] => return Err(ContentError::Sound("the match has no fighters".to_string())),
        };
        let victory = m.clock.victory(t_ko);
        grid.t_reassemble = grid.bar_t(f64::from(victory + VICTORY.0)).min(grid.dur);
        // the show's winner: the pair's instrument the winning side plays, the first's when it plays both or neither
        // (every winning instrument plays its victory on its own bus, so the show's solo bus is never used)
        let plays = |name: &str| m.fighters.iter().any(|f| f.side == winner && f.name == name);
        let win = usize::from(!plays(&a) && plays(&b));
        let show = Show {
            names: [a, b],
            win,
            lose: 1 - win,
            t_ko,
            t_hs: t_ko,
            t_solo: grid.bar_t(f64::from(victory)),
            caps_ability: [Vec::new(), Vec::new()],
            cap_ko: Vec::new(),
            cap_wins: Vec::new(),
            cap_comment: Vec::new(),
            captions: Vec::new(),
            grid,
        };
        Ok(DiveSound {
            rec: recording(m, &show, t_ko),
            score: dive_score(m, &voices, t_ko, winner, victory as usize),
            show,
        })
    }
}

/// The instruments of the match `m`, each once, in line-up order: the first two are the music's pair, so a Free For All
/// whose first two fighters play one instrument pairs it with the next one.
pub fn dive_voices(m: &Match) -> Vec<String> {
    let mut voices: Vec<String> = Vec::new();
    for f in &m.fighters {
        if !voices.contains(&f.name) {
            voices.push(f.name.clone());
        }
    }
    voices
}

/// What the log says about one turn: when its fighter steps, when its hits land, and when it goes out itself. Seconds, in
/// order, one entry a moment.
#[derive(Default)]
struct Read {
    bar: bool,
    steps: Vec<f64>,
    hits: Vec<f64>,
    out: Option<f64>,
}

/// Adds `t` to `ts` unless it is there.
fn once(ts: &mut Vec<f64>, t: f64) {
    if !ts.iter().any(|x| (x - t).abs() < SAME) {
        ts.push(t);
        ts.sort_by(f64::total_cmp);
    }
}

/// Reads turn `t` of `m` from the log: its fighter's steps, and as its hits what its move does to somebody's health
/// (what has stayed on the stage from an earlier one hits by itself, and is none of them).
fn read(m: &Match, t: &Turn) -> Read {
    let mut r = Read::default();
    for e in m.log.iter().filter(|e| e.sn == t.sn) {
        let at = m.clock.at(e.beat);
        match &e.what {
            What::Turn { .. } => r.bar = true,
            What::Move {
                who, how: How::Step, ..
            } if *who == t.who => once(&mut r.steps, at),
            What::Hurt {
                by, from: Cause::Hit, ..
            } if *by == t.who => once(&mut r.hits, at),
            What::Out { who, .. } if *who == t.who && r.out.is_none() => r.out = Some(at),
            _ => {}
        }
    }
    r
}

/// The specials whose hit falls out of a silence: the MIC's MIC DROP (it lets go, and it falls), and the BASS OBOE's
/// THE LAST GRAIN (tink, and it weighs a ton).
fn hush(fighter: &str, slot: Slot) -> Hush {
    match (fighter, slot) {
        ("VOICE", Slot::Low) => Hush::Silent,
        ("BASS OBOE", Slot::Low) => Hush::Tink,
        _ => Hush::No,
    }
}

/// The match `m` as its score reads it: every turn that has a bar, with its fighter's instrument (its place in
/// `voices`), steps (when they are seen: somebody who is still being hit sets off a little later) and hits; what hits
/// by itself; who goes out; and the winners still standing, the one who landed the last hit first.
fn dive_score(m: &Match, voices: &[String], ko: f64, winner: u8, victory: usize) -> DiveScore {
    let voice = |f: usize| -> u8 {
        let name = m.fighters.get(f).map_or("", |x| x.name.as_str());
        voices.iter().position(|v| v == name).unwrap_or(0) as u8
    };
    let lineup = m
        .order
        .iter()
        .flat_map(|&side| m.of_side(side).map(move |f| (side, voice(f))))
        .collect();
    let seen = direct(m, &Geo::of(&m.stage), &[]);
    let mut turns: Vec<DiveTurn> = m
        .turns
        .iter()
        .map(|t| (t, read(m, t)))
        .filter(|(_, r)| r.bar)
        .map(|(t, mut r)| {
            let steps = (seen.acts.iter().filter(|a| a.sn == t.sn)).flat_map(|a| a.steps.iter().map(|s| s.t.1));
            r.steps.iter_mut().zip(steps).for_each(|(t, seen)| *t = seen);
            (t, r)
        })
        .map(|(t, r)| DiveTurn {
            bar: t.n as usize + 1,
            side: t.side,
            voice: voice(t.who),
            force: match t.play {
                Play::Move(Slot::Lv3 | Slot::Low) => Force::Hard,
                Play::Move(Slot::Lv2) => Force::Strong,
                Play::Move(Slot::Ability) if !r.hits.is_empty() => Force::Plain,
                Play::Move(Slot::Ability) | Play::Spoilt(_) => Force::Soft,
                Play::Walk | Play::Missed | Play::Taken => Force::Nothing,
            },
            hush: match t.play {
                Play::Move(slot) => hush(m.fighters.get(t.who).map_or("", |x| x.name.as_str()), slot),
                _ => Hush::No,
            },
            steps: r.steps,
            hits: r.hits,
            out: r.out,
            ..DiveTurn::default()
        })
        .collect();
    let n = turns.len();
    let early = n.saturating_sub(COOL);
    for (i, t) in turns.iter_mut().enumerate() {
        t.cool = i >= early;
        let (from, to, place, of) = if t.cool {
            (RAMP.2, 1.0, i - early, n - early)
        } else {
            (RAMP.0, RAMP.1, i, early)
        };
        t.ramp = from + (to - from) * place as f64 / (of.max(2) - 1) as f64;
    }
    let mut booms: Vec<(f64, u8)> = Vec::new();
    for e in &m.log {
        // (what stays on the stage sounds like its fighter whenever it hits somebody)
        if let What::Hurt {
            by, from: Cause::Own, ..
        } = e.what
        {
            let boom = (m.clock.at(e.beat), voice(by));
            if !booms.iter().any(|b| b.1 == boom.1 && (b.0 - boom.0).abs() < SAME) {
                booms.push(boom);
            }
        }
    }
    let mut falls: Vec<Fall> = Vec::new();
    for o in &m.outs {
        let (t, v) = (m.clock.at(o.beat), voice(o.who));
        falls.push(Fall {
            t,
            land: m.clock.at(o.beat + FLIGHT),
            voice: v,
            nth: falls.iter().filter(|f| f.voice == v && (f.t - t).abs() < SAME).count() as u8,
        });
    }
    // the winners still standing, the one who landed the last hit first
    let mut standing: Vec<usize> = m
        .of_side(winner)
        .filter(|&f| m.hp.get(f).is_some_and(|&hp| hp > 0) && m.outs.iter().all(|o| o.who != f))
        .collect();
    let last = m.ko().map(|o| o.by);
    standing.sort_by_key(|&f| Some(f) != last);
    let mut winners: Vec<(u8, u8)> = Vec::new();
    for f in standing {
        match winners.iter_mut().find(|w| w.0 == voice(f)) {
            Some(w) => w.1 += 1,
            None => winners.push((voice(f), 1)),
        }
    }
    DiveScore {
        bar: m.clock.bar,
        n_bars: m.clock.bars as usize,
        voices: voices.to_vec(),
        lineup,
        turns,
        booms,
        falls,
        ko,
        victory,
        winners,
    }
}

/// The match `m` as a recording of boxing's shape on the show's grid: both of the pair at full health at every frame
/// from the first turn to the K.O. (no note takes on a hurt tone), their levels, 1, then 2 and 3 once their LV2 and LV3
/// have been ready (the SYNTH's notes sound by its level), and the `ko` event.
fn recording(m: &Match, show: &Show, t_ko: f64) -> Recording {
    let grid = &show.grid;
    let fps = f64::from(grid.fps);
    let frames = ((t_ko - grid.t_fight) * fps).floor().max(0.0) as usize + 1;
    let opens = [0, 1].map(|k: usize| {
        let who = m.fighters.iter().position(|f| f.name == show.names[k]);
        [Slot::Lv2, Slot::Lv3].map(|slot| {
            let first = m.lights.iter().find(|l| Some(l.who) == who && l.slot == slot && l.on);
            first.map_or(f64::INFINITY, |l| m.clock.at(l.beat))
        })
    });
    let levels = (0..frames).flat_map(|i| {
        let t = grid.t_fight + i as f64 / fps + 1e-9;
        opens.map(|from| 1 + from.iter().filter(|&&open| t >= open).count() as i64)
    });
    let rules = [("bpm", grid.bpm), ("beat", grid.beat), ("t_fight", grid.t_fight)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), Value::Float(v)))
        .collect();
    Recording {
        format: RECORDING_FORMAT,
        source: Source::studio(),
        names: show.names.to_vec(),
        seed: m.seed,
        winner: Some(show.win),
        t_ko: Some(t_ko),
        f0: (grid.t_fight * fps).round() as usize,
        fps: grid.fps,
        corner: vec![[0.0, 0.0]; 2],
        rules,
        events: vec![Event {
            t: t_ko,
            kind: "ko".to_string(),
            fields: vec![Value::Int(show.lose as i64), Value::Int(show.win as i64)],
        }],
        arrays: [
            (
                "HP".to_string(),
                Array::F64 {
                    shape: vec![frames, 2],
                    data: vec![100.0; frames * 2],
                },
            ),
            (
                "LV".to_string(),
                Array::I64 {
                    shape: vec![frames, 2],
                    data: levels.collect(),
                },
            ),
        ]
        .into_iter()
        .collect(),
    }
}

/// The theme of the Stage Dive `ff`, once the file is one this app can play.
///
/// # Errors
/// What `FightFile::validate` refuses, a file of another game, an unknown theme, or one not ported.
fn dive_theme(ff: &FightFile) -> Result<&'static Theme, ContentError> {
    ff.validate(&name_status)?;
    if ff.game != Game::StageDive {
        return Err(ContentError::field("game", "this is not a Stage Dive file"));
    }
    let theme = theme_of(ff)?;
    if !theme.ported {
        return Err(themes::not_ported(theme.name));
    }
    Ok(theme)
}

/// The build of the match `sound` under `ff`: its music context (the pair as its two fighters, every other
/// instrument's voice among the theme's), the theme's Composed band, the pair's parts and the other instruments,
/// before Composer 2 writes the turns.
///
/// # Errors
/// As [`build_dive_soundtrack`].
pub(crate) fn dive_context<'a>(
    sound: &'a DiveSound,
    ff: &'a FightFile,
) -> Result<(SoundBuild<'a>, Vec<OtherVoice>), ContentError> {
    let theme = dive_theme(ff)?;
    let names = &sound.show.names;
    let [a, b] = [player(&names[0], 0, ff)?, player(&names[1], 1, ff)?];
    let others: Vec<&String> = sound.score.voices.iter().skip(2).collect();
    let mut voices = theme.bed_voices()?;
    let wanted = names.iter().chain(others.iter().copied()).flat_map(|n| {
        crate::fighters::part_voices(n)
            .iter()
            .copied()
            .map(String::from)
            .chain([n.clone()])
    });
    for name in wanted {
        let pp = roster()
            .iter()
            .find(|f| f.name == name)
            .map_or(name.clone(), |f| f.pp.clone());
        let played = a.cfg.pp == pp || b.cfg.pp == pp || voices.iter().any(|v| v.name() == pp);
        if !played && let Some(v) = crate::fighters::voice(&name) {
            voices.push(v);
        }
    }
    let mut ctx = MusicCtx::new(&sound.show, &sound.rec, ff, [a.cfg, b.cfg], [a.voice, b.voice], voices)?;
    let style = composed_parts::style_of(ff.music.melody_style.as_deref());
    let mut polish = composed_parts::polish(names, style, None);
    for name in &others {
        polish.parts.insert((*name).clone(), composed_parts::part_note(name));
    }
    let bed = theme.bed_with(
        themes::COMPOSED,
        &theme.options_of(ff)?,
        Vec::new(),
        ff.music.music_seed,
    )?;
    polish.band = bed.buses().iter().map(|(bus, _)| (*bus).to_string()).collect();
    let mut other_voices = Vec::new();
    for (i, name) in others.iter().enumerate() {
        let missing = || ContentError::field("stage_dive.sides", format!("{name} has no part in the score yet"));
        let cfg = roster().iter().find(|f| f.name == **name).ok_or_else(missing)?;
        // its part (on alternate sides, for its pan) gives where its written notes sit
        let part = crate::fighters::sound(name, i % 2, ff).ok_or_else(missing)?;
        other_voices.push(OtherVoice {
            name: (*name).clone(),
            pp: cfg.pp.clone(),
            bus: fighter_bus(name, polish.band.iter().map(String::as_str)),
            pan: part.written_pan(),
            gain: part.written_gain(),
        });
    }
    ctx.polish = Some(polish);
    Ok((
        SoundBuild {
            ctx,
            bed,
            sounds: [a.part, b.part],
        },
        other_voices,
    ))
}

/// The master's plan of `build` with the other instruments as fighters of their own ([`polish::Plan::others`]) and the
/// band `still` there ([`DiveScore::rests`]).
fn dive_plan(build: &SoundBuild, others: &[OtherVoice], still: &[(f64, f64)]) -> Option<polish::Plan> {
    let mut plan = build.plan(None)?;
    plan.still = still.to_vec();
    plan.hold_peaks = true;
    plan.others = others
        .iter()
        .map(|o| {
            let saved = levels_table::of(&o.name);
            polish::Part {
                bus: o.bus.clone(),
                saved: saved.map(|s| s.gain),
                low: saved.is_some_and(|s| s.low()),
                piercing: saved.is_some_and(|s| s.piercing()),
                space: build.ctx.engine2_of(&o.pp).map(|i| i.space),
            }
        })
        .collect();
    Some(plan)
}

/// The match of `seed` under the Stage Dive `ff`: the match [`build_dive_soundtrack`] scores, for a caller that does not
/// run the engine itself (the command line's `sound`).
///
/// # Errors
/// [`ContentError::FightFile`]: the file is no Stage Dive the engine can set up (another game, counts that do not
/// fit its kind, a fighter with no moves here).
pub fn dive_match(ff: &FightFile, seed: u64) -> Result<Match, ContentError> {
    let setup = Setup::from_fight_file(ff, seed).map_err(|e| ContentError::field("stage_dive", e.to_string()))?;
    Ok(run(&setup))
}

/// The soundtrack of the Stage Dive match `m` under its fight file `ff`: the master and every bus after it, each
/// `bf_sound::NA` frames long. The same match and fight file give the same samples, bit for bit.
///
/// # Errors
/// - [`ContentError::FightFile`]: the file is not a Stage Dive this app can play (`FightFile::validate`, an unknown
///   or unported theme, a fighter whose voice or part is not in this app).
/// - [`ContentError::Sound`]: the match has no K.O., every fighter plays one instrument, an instrument has no idiom
///   sheet, the theme's band cannot play the turns, or the sound code stopped (a panic inside it is caught and
///   reported).
pub fn build_dive_soundtrack(m: &Match, ff: &FightFile) -> Result<Soundtrack, ContentError> {
    dive_theme(ff)?;
    let sound = DiveSound::of(m)?;
    let built = catch_unwind(AssertUnwindSafe(|| -> Result<Soundtrack, ContentError> {
        let (mut build, others) = dive_context(&sound, ff)?;
        let theme = theme_of(ff)?;
        let bed = build.bed.as_ref();
        composer2::dive::write_dive_turns(theme.name, &mut build.ctx, &sound.score, &|s| bed.swung(s))?;
        let parts = [build.sounds[0].as_ref(), build.sounds[1].as_ref()];
        make_parts(&build.ctx, parts)?;
        let mix = score_dive(&build.ctx, build.bed.as_ref(), parts, &others, &sound.score)?;
        Ok(match dive_plan(&build, &others, &sound.score.rests()) {
            Some(plan) => polish::master(&mix, &build.levels(), &plan).0,
            None => build.master(&mix),
        })
    }));
    match built {
        Ok(result) => result,
        Err(payload) => Err(ContentError::Sound(panic_text(payload))),
    }
}

/// How a Stage Dive soundtrack sits: its loudness, LUFS, and how far each instrument (by roster name, in
/// [`DiveScore::voices`]' order) stands over the band from the first turn to the K.O. where the band plays, dB
/// ([`heard::over_still_band`] on the stems; `None` for one never heard there).
#[derive(Clone, Debug, PartialEq)]
pub struct DiveLevels {
    pub lufs: f64,
    pub over_band: Vec<(String, Option<f64>)>,
}

/// The buses the instruments of the Stage Dive `m` under `ff` play on, in [`DiveScore::voices`]' order.
///
/// # Errors
/// As [`build_dive_soundtrack`], for the fight file alone.
pub fn dive_buses(m: &Match, ff: &FightFile) -> Result<Vec<(String, String)>, ContentError> {
    let theme = dive_theme(ff)?;
    let bed = theme.bed(themes::COMPOSED, &theme.options_of(ff)?)?;
    Ok(dive_voices(m)
        .into_iter()
        .map(|name| {
            let bus = fighter_bus(&name, bed.buses().iter().map(|(bus, _)| *bus));
            (name, bus)
        })
        .collect())
}

/// The levels of the soundtrack `st` of the match `m` under `ff`.
///
/// # Errors
/// As [`dive_buses`]; or the match has no K.O.
pub fn dive_levels(m: &Match, ff: &FightFile, st: &Soundtrack) -> Result<DiveLevels, ContentError> {
    let buses = dive_buses(m, ff)?;
    let sound = DiveSound::of(m)?;
    let span = (sound.show.grid.t_fight, sound.show.t_ko);
    let still = sound.score.rests();
    let mut band = vec![[0.0; 2]; st.master.len()];
    for (name, x) in &st.stems {
        if name != polish::SOLO && !buses.iter().any(|(_, b)| b == name) {
            for (b, f) in band.iter_mut().zip(x) {
                b[0] += f[0];
                b[1] += f[1];
            }
        }
    }
    let over_band = buses
        .into_iter()
        .map(|(name, bus)| {
            let over = st
                .stems
                .get(&bus)
                .and_then(|x| heard::over_still_band(x, &band, span, &still));
            (name, over)
        })
        .collect();
    Ok(DiveLevels {
        lufs: heard::integrated(&st.master),
        over_band,
    })
}

#[cfg(test)]
mod tests;
