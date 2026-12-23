//! Stage Dive's soundtrack (design `docs/studio/2026-12-17-stage-dive-design.md` section 7): from a match and its
//! fight file to the mastered soundtrack, as [`crate::build_bar_soundtrack`] makes Bar Fight's, widened to a line-up
//! of up to six instruments.
//!
//! The music reads a match as [`DiveSound`]: Bar Fight's turn score ([`BarScore`], with [`BarScore::stage_dive`]
//! and its Stage Dive fields filled: every instrument, each turn's mover's instrument, steps and dives, the round
//! stings), a show whose two fighters are the music's pair (the first two different instruments in line-up order,
//! [`dive_voices`]) and whose times are the match's clock, and a recording of boxing's shape that holds only the K.O.
//! (a Stage Dive has no health). The pair are the music context's two fighters; every other instrument's voice joins
//! the theme's voices, so its notes share the build's one cache and gains, and plays on a bus of its own
//! ([`OtherVoice`]).
//!
//! The band is the theme's Composed arrangement whatever the file's arrangement says; Composer 2 writes every
//! instrument ([`composer2::dive::write_dive_turns`]); the score is music only ([`score_dive`]: no crowd, no stage
//! sounds); the levels and the master are boxing's Composed ones, every instrument [`bf_sound::polish::OVER_BAND`]
//! dB over the band from the first turn to the K.O. ([`bf_sound::polish::Plan::others`]), -14 LUFS.

use std::panic::{AssertUnwindSafe, catch_unwind};

use bf_barfight::time::{VICTORY_BARS, victory_bar};
use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, Game};
use bf_core::grid::Grid;
use bf_core::recording::{Array, RECORDING_FORMAT, Recording, Source};
use bf_core::show::Show;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::music::bar::{BarScore, BarTurn, DiveNote, OtherVoice, score_dive};
use bf_sound::music::{MusicCtx, fighter_bus};
use bf_sound::polish;
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind;
use bf_stagedive::play::{Setup, run};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Turn, TurnPlay};
use bf_stagedive::time::TurnTimes;
use bf_stagedive::world::MoveEnd;

use crate::bar_soundtrack::FIGHT_BAR;
use crate::error::ContentError;
use crate::registry::{name_status, roster};
use crate::soundtrack::{SoundBuild, make_parts, panic_text, player, theme_of};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2, levels_table};

/// What the music reads of a Stage Dive: the show, a recording of boxing's shape holding the K.O., the turns, and
/// each fighter's side and instrument in the opening's order.
#[derive(Clone, Debug)]
pub struct DiveSound {
    pub rec: Recording,
    pub show: Show,
    pub score: BarScore,
    /// Each fighter's side and instrument (its index in [`BarScore::voices`]), the opener's side first (a Free For
    /// All: its drawn turn order).
    pub lineup: Vec<(u8, u8)>,
}

impl DiveSound {
    /// The music's reading of the match `m`.
    ///
    /// # Errors
    /// The match has no K.O., its clock is not one of the video's, or every fighter plays one instrument (a mirror),
    /// which the music cannot tell apart.
    pub fn of(m: &Match) -> Result<DiveSound, ContentError> {
        let (Some(t_ko), Some(winner)) = (m.t_ko, m.winner) else {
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
        let victory = victory_bar(t_ko, &m.clock);
        grid.t_reassemble = grid.bar_t((victory + VICTORY_BARS) as f64).min(grid.dur);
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
            t_solo: grid.bar_t(victory as f64),
            caps_ability: [Vec::new(), Vec::new()],
            cap_ko: Vec::new(),
            cap_wins: Vec::new(),
            cap_comment: Vec::new(),
            captions: Vec::new(),
            grid,
        };
        let rec = recording(m, &show, t_ko);
        let (mut score, lineup) = dive_score(m);
        score.victory = Some(victory);
        Ok(DiveSound {
            rec,
            show,
            score,
            lineup,
        })
    }
}

/// The instruments of the match `m`, each once, in line-up order: the first two are the music's pair (Ruling 54), so a
/// Free For All whose first two fighters play one instrument pairs it with the next one.
pub fn dive_voices(m: &Match) -> Vec<String> {
    let mut voices: Vec<String> = Vec::new();
    for f in &m.fighters {
        if !voices.contains(&f.name) {
            voices.push(f.name.clone());
        }
    }
    voices
}

/// Everybody's knock-out in the first version's record: who, and when it lands and is seen to land (the picture, which knew
/// that better, plays the new record now).
fn landings(m: &Match) -> Vec<(usize, f64, f64)> {
    let outs = m.turns.iter().flat_map(|t| &t.outs);
    outs.map(|o| (o.who, o.t, o.t)).collect()
}

/// The turns of the match `m` as the score reads them (its `victory` is left to [`DiveSound::of`]), and each
/// fighter's side and instrument in the opening's order.
///
/// A played turn (a move, a special, a push at nobody) has its mover's instrument and steps, one push on the one
/// and, for a special, one on each later push; every turn has its dives (a beat's rest where the record lands each; the
/// falling fighter's note from its strike to where the viewer sees it land, and the glass there:
/// [`landings`]) and the low sting where a LOW lights in it. A round card has no
/// turn of its own: its round winner's sting starts on beat 3 of its first bar. The ramp is Bar Fight's.
pub fn dive_score(m: &Match) -> (BarScore, Vec<(u8, u8)>) {
    let voices = dive_voices(m);
    let voice = |f: usize| -> u8 {
        let name = m.fighters.get(f).map_or("", |x| x.name.as_str());
        voices.iter().position(|v| v == name).unwrap_or(0) as u8
    };
    let ramp = |n: u32| match m.clock.ko_turns().first() {
        Some(&first) if first > 4 => (f64::from(n.saturating_sub(1)) / f64::from(first - 4)).clamp(0.0, 1.0),
        _ => 1.0,
    };
    let beat = m.clock.beat();
    let seen = landings(m);
    let shown = |who: usize, t: f64| seen.iter().find(|l| l.0 == who && l.1 == t).map_or(t, |l| l.2);
    let mut lineup = Vec::new();
    for &side in &m.order {
        for (f, x) in m.fighters.iter().enumerate().filter(|(_, x)| x.side == side) {
            lineup.push((x.side, voice(f)));
        }
    }
    let mut turns = Vec::new();
    let mut round_stings = Vec::new();
    for t in &m.turns {
        if let TurnPlay::RoundCard { round, .. } = t.play {
            let won = m.rounds.get(usize::from(round).saturating_sub(2)).copied();
            if let Some(f) = won.and_then(|w| m.fighters.iter().position(|x| x.side == w)) {
                round_stings.push((t.t_start + 2.0 * beat, voice(f)));
            }
            continue;
        }
        let played = t
            .mover
            .filter(|_| matches!(t.play, TurnPlay::Move | TurnPlay::Special { .. } | TurnPlay::Nobody));
        let special = matches!(t.play, TurnPlay::Special { .. });
        let mut hits = Vec::new();
        if played.is_some() {
            hits.push(t.t_one);
            if special {
                for e in t.events.iter().filter(|e| e.t > t.t_one + 1e-6 && pushes(&e.what)) {
                    if !hits.iter().any(|h: &f64| (h - e.t).abs() < 1e-6) {
                        hits.push(e.t);
                    }
                }
                hits.sort_by(f64::total_cmp);
            }
        }
        let dives: Vec<DiveNote> = t
            .outs
            .iter()
            .map(|o| DiveNote {
                t_strike: strike_of(t, o.who).unwrap_or(o.t - beat).min(o.t),
                t_land: shown(o.who, o.t),
                voice: voice(o.who),
            })
            .collect();
        if played.is_none() && dives.is_empty() {
            continue;
        }
        turns.push(BarTurn {
            side: t.side,
            aim_bar: (2 * t.n).saturating_sub(1) as usize,
            special,
            hits,
            pops: t.outs.iter().map(|o| o.t).collect(),
            glass: dives.iter().map(|d| d.t_land).collect(),
            low_sting: m
                .unlocks
                .iter()
                .find(|u| u.level == Level::Low && t.t_start <= u.t && u.t < t.t_end)
                .map(|u| u.t),
            ramp: ramp(t.n),
            voice: played.map_or(0, voice),
            steps: if played.is_some() {
                t.steps.iter().map(|s| s.0).collect()
            } else {
                Vec::new()
            },
            dives,
        });
    }
    let score = BarScore {
        bar: m.clock.bar,
        n_bars: m.clock.bars as usize,
        lineup: lineup.iter().map(|f| f.0).collect(),
        turns,
        ko: m.t_ko.zip(m.winner),
        victory: None,
        voices,
        round_stings,
        stage_dive: true,
    };
    (score, lineup)
}

/// Whether `what` pushes somebody: a special's later push the band hits with.
fn pushes(what: &What) -> bool {
    matches!(what, What::Moved(_) | What::Thrown(_) | What::Swapped { .. })
}

/// When the push that put fighter `who` out in turn `t` was struck, if a push did.
fn strike_of(t: &Turn, who: usize) -> Option<f64> {
    t.pops.iter().chain(&t.events).find_map(|e| match &e.what {
        What::Moved(mv) | What::Thrown(mv) if mv.who == who && matches!(mv.end, MoveEnd::Out { .. }) => {
            Some(e.t_strike)
        }
        _ => None,
    })
}

/// The match `m` as a recording of boxing's shape on the show's grid: both of the pair at full health at every frame
/// from the first turn to the K.O. (a Stage Dive has no health, so no note takes on a hurt tone) and the `ko` event.
fn recording(m: &Match, show: &Show, t_ko: f64) -> Recording {
    let grid = &show.grid;
    let fps = f64::from(grid.fps);
    let frames = ((t_ko - grid.t_fight) * fps).floor().max(0.0) as usize + 1;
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
        arrays: [(
            "HP".to_string(),
            Array::F64 {
                shape: vec![frames, 2],
                data: vec![100.0; frames * 2],
            },
        )]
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

/// The master's plan of `build` with the other instruments as fighters of their own ([`polish::Plan::others`]).
fn dive_plan(build: &SoundBuild, others: &[OtherVoice]) -> Option<polish::Plan> {
    let mut plan = build.plan(None)?;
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

/// The match of `seed` under the Stage Dive `ff`, recorded (steps and all): the match [`build_dive_soundtrack`]
/// scores, for a caller that does not run the engine itself (the command line's `sound`).
///
/// # Errors
/// [`ContentError::FightFile`]: the file is no Stage Dive the engine can set up (another game, counts that do not
/// fit its kind, a fighter with no Stage Dive row).
pub fn dive_match(ff: &FightFile, seed: u64) -> Result<Match, ContentError> {
    let setup = Setup::from_fight_file(ff, seed).map_err(|e| ContentError::field("stage_dive", e.to_string()))?;
    Ok(run(&setup, true))
}

/// The soundtrack of the Stage Dive match `m` (recorded, so its steps are there) under its fight file `ff`: the
/// master and every bus after it, each `bf_sound::NA` frames long. The same match and fight file give the same
/// samples, bit for bit.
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
        composer2::dive::write_dive_turns(theme.name, &mut build.ctx, &sound.score, &sound.lineup, &|s| {
            bed.swung(s)
        })?;
        let parts = [build.sounds[0].as_ref(), build.sounds[1].as_ref()];
        make_parts(&build.ctx, parts)?;
        let mix = score_dive(&build.ctx, build.bed.as_ref(), parts, &others, &sound.score)?;
        Ok(match dive_plan(&build, &others) {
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
/// [`BarScore::voices`]' order) stands over the band from the first turn to the K.O., dB ([`heard::over_band`] on
/// the stems; `None` for one never heard there).
#[derive(Clone, Debug, PartialEq)]
pub struct DiveLevels {
    pub lufs: f64,
    pub over_band: Vec<(String, Option<f64>)>,
}

/// The buses the instruments of the Stage Dive `m` under `ff` play on, in [`BarScore::voices`]' order.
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
    let (from, to) = (sound.show.grid.t_fight, sound.show.t_ko);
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
            let over = st.stems.get(&bus).and_then(|x| heard::over_band(x, &band, from, to));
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
