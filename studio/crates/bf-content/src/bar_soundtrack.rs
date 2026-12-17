//! Bar Fight's soundtrack (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): from a match and its fight
//! file to the mastered soundtrack, as [`crate::build_soundtrack`] makes boxing's.
//!
//! The music reads a match as it reads a boxing fight ([`BarSound`]): a recording of boxing's shape (each side's HP,
//! a tenth of its total so 1000 reads as boxing's 100, at every frame from the first aim to the K.O.; a `hit` event
//! for every hit of one side on the other; the `ko` event), a show whose times are the match's (its clock's bars,
//! the fight from the first aim in bar 1, the two victory bars after the K.O.) and the turns ([`BarScore`]). Every
//! time and the tempo come from the match's clock, never from the fight file's tempo, which the clock was snapped
//! from.
//!
//! The band is the theme's Composed arrangement whatever the file's arrangement says: only a layered bed plays a
//! Bar Fight ([`bf_sound::traits::Bed::play_bar_fight`]). Composer 2 writes the turns
//! ([`composer2::turns::write_turns`]); the score is music only ([`score_bar`]); the levels and the master are
//! boxing's Composed ones ([`bf_sound::polish::master`]: each side [`bf_sound::polish::OVER_BAND`] dB over the band
//! from the first aim to the K.O., -14 LUFS), and the render job's sound fixes come after, as in boxing.

use std::panic::{AssertUnwindSafe, catch_unwind};

use bf_barfight::kit::Level;
use bf_barfight::{BarError, Match, Play, Setup, Side};
use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, Game};
use bf_core::grid::Grid;
use bf_core::recording::{Array, RECORDING_FORMAT, Recording, Source};
use bf_core::show::Show;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::music::bar::{BarScore, BarTurn, score_bar};
use bf_sound::music::{MusicCtx, fighter_bus};

use crate::error::ContentError;
use crate::registry::name_status;
use crate::soundtrack::{SoundBuild, make_parts, panic_text, player, theme_of};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2};

/// The bar the match's music fights from: the first turn's aim. Bar 0 is the opening, under the line-up card.
pub const FIGHT_BAR: usize = 1;

/// The victory starts on the first bar line at least this many bars after the K.O.: the tape stop has its silence.
pub const VICTORY_AFTER: f64 = 0.5;

/// The victory's bars.
pub const VICTORY_BARS: usize = 2;

/// What the music reads of a match: a recording of boxing's shape, the show and the turns.
#[derive(Clone, Debug)]
pub struct BarSound {
    pub rec: Recording,
    pub show: Show,
    pub score: BarScore,
}

impl BarSound {
    /// The music's reading of the match `m`.
    ///
    /// # Errors
    /// The match has no K.O. (no winner or no K.O. time), or its clock is not one of the video's.
    pub fn of(m: &Match) -> Result<BarSound, ContentError> {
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
        let victory = victory_bar(t_ko, &grid);
        // the winner's victory plays to its end (boxing's solo stops at the reassemble)
        grid.t_reassemble = grid.bar_t((victory + VICTORY_BARS) as f64).min(grid.dur);
        let win = winner.index();
        let show = Show {
            names: m.names.clone(),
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
        let rec = recording(m, &show.grid, t_ko, winner);
        let mut score = bar_score(m);
        score.victory = Some(victory);
        Ok(BarSound { rec, show, score })
    }
}

/// The first of the victory bars after a K.O. at `t_ko`: the first bar line [`VICTORY_AFTER`] bars or more after it,
/// and early enough for both victory bars.
pub fn victory_bar(t_ko: f64, grid: &Grid) -> usize {
    let first = (t_ko / grid.bar + VICTORY_AFTER - 1e-9).ceil().max(0.0) as usize;
    first.min(grid.n_bars.saturating_sub(VICTORY_BARS))
}

/// The turns of the match `m` as the score reads them (its `victory` is left to [`BarSound::of`]).
///
/// The line-up is each ball's side in the order the balls take their turns: the opening side's first, then turn
/// and turn about. A turn's ramp is its place on the technique ramp: 0 at the first turn, rising to 1 at the
/// third-to-last turn before the first turn of the K.O. window (`clock.ko_turns()[0]`), then 1 through the K.O.
pub fn bar_score(m: &Match) -> BarScore {
    let ramp = |n: u32| match m.clock.ko_turns().first() {
        // turn `first - 3` is the third-to-last before the window: (n - 1) / (first - 4) reaches 1 there
        Some(&first) if first > 4 => (f64::from(n.saturating_sub(1)) / f64::from(first - 4)).clamp(0.0, 1.0),
        _ => 1.0,
    };
    let mut left = [Side::A, Side::B].map(|s| m.balls.iter().filter(|b| b.side == s).count());
    let mut lineup = Vec::new();
    let mut side = m.opener;
    while left.iter().any(|&n| n > 0) {
        if left[side.index()] > 0 {
            left[side.index()] -= 1;
            lineup.push(side.index() as u8);
        }
        side = side.other();
    }
    let turns = m
        .turns
        .iter()
        .map(|t| BarTurn {
            side: t.side.index() as u8,
            aim_bar: (2 * t.n).saturating_sub(1) as usize,
            special: matches!(t.play, Play::Special { .. }),
            hits: t.hits.iter().map(|h| h.t).collect(),
            pops: t.hits.iter().filter(|h| h.popped).map(|h| h.t).collect(),
            low_sting: m
                .unlocks
                .iter()
                .find(|u| u.level == Level::Low && t.t_aim <= u.t && u.t < t.t_end)
                .map(|u| u.t),
            ramp: ramp(t.n),
        })
        .collect();
    BarScore {
        bar: m.clock.bar,
        n_bars: m.clock.bars as usize,
        lineup,
        turns,
        ko: m.t_ko.zip(m.winner).map(|(t, w)| (t, w.index() as u8)),
        victory: None,
    }
}

/// The match `m` as a recording of boxing's shape on `grid` (the fight from the first aim): the two sides' HP, a
/// tenth of their totals, at every frame up to the K.O. (a turn's hits taking it down as they land, the turn's end
/// setting it to the turn's own count); a `hit` event for every hit of one side on the other (its damage a tenth of
/// the ball's, of the kind the fighter's idiom sheet reads as its ordinary attack); the `ko` event.
fn recording(m: &Match, grid: &Grid, t_ko: f64, winner: Side) -> Recording {
    let side_of = |ball: usize| m.balls.get(ball).map_or(Side::A, |b| b.side);
    let totals = |hp: &[f64]| {
        let mut total = [0.0; 2];
        for (b, ball) in m.balls.iter().enumerate() {
            total[ball.side.index()] += hp.get(b).copied().unwrap_or(0.0);
        }
        total
    };
    let start: Vec<f64> = m.balls.iter().map(|b| b.hp0).collect();
    // each side's total after every change, in time order
    let mut steps: Vec<(f64, [f64; 2])> = Vec::new();
    let mut now = totals(&start);
    for turn in &m.turns {
        for h in &turn.hits {
            now[side_of(h.ball).index()] -= h.damage;
            steps.push((h.t, now));
        }
        now = totals(&turn.hp);
        steps.push((turn.t_end, now));
    }
    let fps = f64::from(grid.fps);
    let frames = ((t_ko - grid.t_fight) * fps).floor().max(0.0) as usize + 1;
    let first = totals(&start);
    let mut hp = Vec::with_capacity(frames * 2);
    let mut at = 0;
    let mut cur = first;
    for i in 0..frames {
        let t = grid.t_fight + i as f64 / fps;
        while at < steps.len() && steps[at].0 <= t + 1e-9 {
            cur = steps[at].1;
            at += 1;
        }
        hp.extend(cur.map(|v| v.max(0.0) / 10.0));
    }
    let plain = |k: usize| {
        composer2::idiom::sheet(&m.names[k])
            .and_then(|s| s.reads.plain_hits.first().copied())
            .unwrap_or("shot")
    };
    let mut events = Vec::new();
    for h in m.turns.iter().flat_map(|t| &t.hits).filter(|h| !h.friendly) {
        let (by, to) = (side_of(h.by).index(), side_of(h.ball).index());
        if by == to {
            continue;
        }
        events.push(Event {
            t: h.t,
            kind: "hit".to_string(),
            fields: vec![
                Value::Int(by as i64),
                Value::Int(to as i64),
                Value::Float(h.damage / 10.0),
                Value::Float(h.x),
                Value::Float(h.y),
                Value::Str(plain(by).to_string()),
                Value::Int(0),
            ],
        });
    }
    events.push(Event {
        t: t_ko,
        kind: "ko".to_string(),
        fields: vec![
            Value::Int(winner.other().index() as i64),
            Value::Int(winner.index() as i64),
        ],
    });
    events.sort_by(|a, b| a.t.total_cmp(&b.t));
    let corner = [Side::A, Side::B].map(|s| m.balls.iter().find(|b| b.side == s).map_or([0.0, 0.0], |b| [b.x, b.y]));
    let rules = [("bpm", grid.bpm), ("beat", grid.beat), ("t_fight", grid.t_fight)]
        .into_iter()
        .map(|(k, v)| (k.to_string(), Value::Float(v)))
        .collect();
    Recording {
        format: RECORDING_FORMAT,
        source: Source::studio(),
        names: m.names.to_vec(),
        seed: m.seed,
        winner: Some(winner.index()),
        t_ko: Some(t_ko),
        f0: (grid.t_fight * fps).round() as usize,
        fps: grid.fps,
        corner: corner.to_vec(),
        rules,
        events,
        arrays: [(
            "HP".to_string(),
            Array::F64 {
                shape: vec![frames, 2],
                data: hp,
            },
        )]
        .into_iter()
        .collect(),
    }
}

/// The theme of the Bar Fight `ff`, once the file is one this app can play.
///
/// # Errors
/// What `FightFile::validate` refuses, a boxing file, an unknown theme, or one not ported.
fn bar_theme(ff: &FightFile) -> Result<&'static Theme, ContentError> {
    ff.validate(&name_status)?;
    if ff.game != Game::BarFight {
        return Err(ContentError::field("game", "this is a boxing fight, not a Bar Fight"));
    }
    let theme = theme_of(ff)?;
    if !theme.ported {
        return Err(themes::not_ported(theme.name));
    }
    Ok(theme)
}

/// The build of the match `sound` under `ff`: its music context, the theme's Composed band and the two sides'
/// parts, before Composer 2 writes the turns (`ctx.written` is still `None`).
///
/// # Errors
/// As [`build_bar_soundtrack`].
pub(crate) fn bar_context<'a>(sound: &'a BarSound, ff: &'a FightFile) -> Result<SoundBuild<'a>, ContentError> {
    let theme = bar_theme(ff)?;
    let names = &sound.show.names;
    let [a, b] = [player(&names[0], 0, ff)?, player(&names[1], 1, ff)?];
    let mut voices = theme.bed_voices()?;
    for name in names.iter().flat_map(|n| crate::fighters::part_voices(n)) {
        let played = a.cfg.pp == *name || b.cfg.pp == *name || voices.iter().any(|v| v.name() == *name);
        if !played && let Some(v) = crate::fighters::voice(name) {
            voices.push(v);
        }
    }
    let mut ctx = MusicCtx::new(&sound.show, &sound.rec, ff, [a.cfg, b.cfg], [a.voice, b.voice], voices)?;
    let style = composed_parts::style_of(ff.music.melody_style.as_deref());
    // no bass hand: every side plays its tune in its own turns, and the band's bass plays throughout
    let mut polish = composed_parts::polish(names, style, None);
    let bed = theme.bed_with(
        themes::COMPOSED,
        &theme.options_of(ff)?,
        Vec::new(),
        ff.music.music_seed,
    )?;
    // a side never plays on a bus of the band
    polish.band = bed.buses().iter().map(|(bus, _)| (*bus).to_string()).collect();
    ctx.polish = Some(polish);
    Ok(SoundBuild {
        ctx,
        bed,
        sounds: [a.part, b.part],
    })
}

/// The buses the two sides of the Bar Fight `ff` play on, side A's first: each fighter's bus beside the theme's
/// Composed band.
///
/// # Errors
/// As [`build_bar_soundtrack`], for the fight file alone.
pub fn bar_fighter_buses(ff: &FightFile) -> Result<[String; 2], ContentError> {
    let theme = bar_theme(ff)?;
    let bed = theme.bed(themes::COMPOSED, &theme.options_of(ff)?)?;
    let [a, b] = ff.fighters.as_slice() else {
        return Err(ContentError::field("fighters", "a fight has two fighters"));
    };
    Ok([a, b].map(|name| fighter_bus(name, bed.buses().iter().map(|(bus, _)| *bus))))
}

/// The match of `seed` under the Bar Fight `ff`, recorded: the match [`build_bar_soundtrack`] scores, for a caller
/// that does not run the Bar Fight engine itself (the command line's `sound`).
///
/// # Errors
/// [`ContentError::FightFile`]: the file is no Bar Fight the engine can set up (a boxing file, not two fighters, a
/// fighter with no Bar Fight shots, a tempo too slow for the K.O. window).
pub fn bar_match(ff: &FightFile, seed: u64) -> Result<Match, ContentError> {
    let setup = Setup::from_fight_file(ff, seed).map_err(|e| {
        let field = match e {
            BarError::Boxing => "game",
            BarError::Fighters | BarError::NoKit(_) => "fighters",
            BarError::Tempo => "tempo_bpm",
        };
        ContentError::field(field, e.to_string())
    })?;
    Ok(bf_barfight::run(&setup, true))
}

/// The soundtrack of the Bar Fight match `m` under its fight file `ff`: the master and every bus after it, each
/// `bf_sound::NA` frames long. The same match and fight file give the same samples, bit for bit.
///
/// # Errors
/// - [`ContentError::FightFile`]: the file is not a Bar Fight this app can play (`FightFile::validate`, an unknown
///   or unported theme, a fighter whose voice or part is not in this app).
/// - [`ContentError::Sound`]: the match has no K.O., a side has no idiom sheet, the theme's band cannot play a Bar
///   Fight, or the sound code stopped (a panic inside it is caught and reported here).
pub fn build_bar_soundtrack(m: &Match, ff: &FightFile) -> Result<Soundtrack, ContentError> {
    bar_theme(ff)?;
    let sound = BarSound::of(m)?;
    let built = catch_unwind(AssertUnwindSafe(|| -> Result<Soundtrack, ContentError> {
        let mut build = bar_context(&sound, ff)?;
        // Composer 2 writes the turns in the band's swing
        let theme = theme_of(ff)?;
        let bed = build.bed.as_ref();
        composer2::turns::write_turns(theme.name, &mut build.ctx, &sound.score, &|s| bed.swung(s))?;
        let parts = [build.sounds[0].as_ref(), build.sounds[1].as_ref()];
        // the parts are made as the kit makes them, side A's first
        make_parts(&build.ctx, parts)?;
        let mix = score_bar(&build.ctx, build.bed.as_ref(), parts, &sound.score)?;
        Ok(build.master(&mix))
    }));
    match built {
        Ok(result) => result,
        Err(payload) => Err(ContentError::Sound(panic_text(payload))),
    }
}

/// How a Bar Fight soundtrack sits: its loudness, LUFS, and how far each side stands over the band from the first
/// aim to the K.O., dB ([`heard::over_band`] on the stems; `None` for a side that never sounds there).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarLevels {
    pub lufs: f64,
    pub over_band: [Option<f64>; 2],
}

/// The levels of the soundtrack `st` of the match `m` under `ff`.
///
/// # Errors
/// As [`bar_fighter_buses`]; or the match has no K.O.
pub fn bar_levels(m: &Match, ff: &FightFile, st: &Soundtrack) -> Result<BarLevels, ContentError> {
    let buses = bar_fighter_buses(ff)?;
    let sound = BarSound::of(m)?;
    let (from, to) = (sound.show.grid.t_fight, sound.show.t_ko);
    let len = st.master.len();
    let mut band = vec![[0.0; 2]; len];
    for (name, x) in &st.stems {
        if name != "solo" && !buses.contains(name) {
            for (b, f) in band.iter_mut().zip(x) {
                b[0] += f[0];
                b[1] += f[1];
            }
        }
    }
    let over = |k: usize| {
        st.stems
            .get(&buses[k])
            .and_then(|x| heard::over_band(x, &band, from, to))
    };
    Ok(BarLevels {
        lufs: heard::integrated(&st.master),
        over_band: [over(0), over(1)],
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bf_core::fightfile::BarSettings;

    /// The Studio's FLUTE vs TROMBONE as a Bar Fight, `balls` a side, at its tempo (34 bars, the K.O. window turn
    /// 14), with no handicap.
    pub(crate) fn bar_file(balls: u8) -> FightFile {
        let mut ff = FightFile::parse(include_str!("../../../fights/flute_vs_trombone.toml")).expect("the fight");
        ff.game = Game::BarFight;
        ff.bar = BarSettings {
            balls,
            cover: 0.25,
            mix: 1.0,
        };
        ff.handicap = vec![1.0, 1.0];
        ff
    }

    /// The first seed from `from` whose match of `ff` ends by K.O. in a turn of the K.O. window.
    pub(crate) fn ko_match(ff: &FightFile, from: u64) -> Match {
        (from..from + 200)
            .map(|seed| bar_match(ff, seed).expect("a Bar Fight"))
            .find(|m| m.ko_turn.is_some_and(|n| m.clock.ko_turns().contains(&n)))
            .expect("a K.O. in the window within 200 seeds")
    }

    /// The loop join as the render's check measures it: the level step between the last and the first 20 ms, dB,
    /// and whether the sound jumps where the video loops (a click).
    fn loop_join(master: &[[f64; 2]]) -> (f64, bool) {
        let x: Vec<f64> = master.iter().map(|f| (f[0] + f[1]) / 2.0).collect();
        let n = (0.02 * bf_sound::SRF) as usize;
        let level = |s: &[f64]| {
            let ms = s.iter().map(|v| v * v).sum::<f64>() / s.len() as f64;
            20.0 * bf_core::dmath::log10(ms.sqrt() + 1e-9)
        };
        let step = (level(&x[x.len() - n..]) - level(&x[..n])).abs();
        let mut diffs: Vec<f64> = x[..bf_sound::SR].windows(2).map(|w| (w[1] - w[0]).abs()).collect();
        diffs.sort_by(f64::total_cmp);
        let typical = diffs[diffs.len() / 2];
        let jump = (x[x.len() - 1] - x[0]).abs();
        (step, jump > 0.08f64.max(12.0 * typical))
    }

    /// A Bar Fight's soundtrack sits as boxing's does: -14 LUFS, each side 3 dB over the band between the first aim
    /// and the K.O., and no step or click where the video loops. The same match gives the same samples.
    #[test]
    fn bar_soundtrack_levels() {
        let ff = bar_file(3);
        let m = ko_match(&ff, 1);
        let st = build_bar_soundtrack(&m, &ff).expect("the soundtrack");
        assert_eq!(st.master.len(), bf_sound::NA);
        let levels = bar_levels(&m, &ff, &st).expect("the levels");
        assert!((levels.lufs + 14.0).abs() <= 0.5, "{levels:?}");
        for k in 0..2 {
            let over = levels.over_band[k].unwrap_or_else(|| panic!("side {k} never sounds: {levels:?}"));
            assert!(
                (over - bf_sound::polish::OVER_BAND).abs() <= 1.5,
                "side {k}: {levels:?}"
            );
        }
        let (step, click) = loop_join(&st.master);
        assert!(step <= 6.0 && !click, "the loop join: {step:.1} dB, click {click}");
        assert_eq!(build_bar_soundtrack(&m, &ff).expect("again").master, st.master);
    }
}
