//! Bar Fight's soundtrack (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): from a match and its fight
//! file to the mastered soundtrack, as [`crate::build_soundtrack`] makes boxing's.
//!
//! The music reads a match as it reads a boxing fight ([`BarSound`]): a recording of boxing's shape (each side's HP,
//! a tenth of its total so 1000 reads as boxing's 100, at every frame from the first aim to the K.O.; a `hit` event
//! for every hit of one side on the other; the `ko` event), a show whose times are the match's (its clock's bars,
//! the fight from the first aim in bar 1, the two victory bars after the K.O., timed by [`victory_bar`] as the winner
//! card is) and the turns ([`BarScore`]). Every time and the tempo come from the match's clock, never from the fight
//! file's tempo, which the clock was snapped from.
//!
//! The band is the theme's Composed arrangement whatever the file's arrangement says: only a layered bed plays a
//! Bar Fight ([`bf_sound::traits::Bed::play_bar_fight`]). Composer 2 writes the turns
//! ([`composer2::turns::write_turns`]); the score is music only ([`score_bar`]); the levels and the master are
//! boxing's Composed ones (each side [`bf_sound::polish::OVER_BAND`] dB over the band where the turns play plain groove,
//! -14 LUFS), and over them the master lays the blows, the breaths before them and the single sounds as the score lists
//! them ([`bf_sound::polish::blows`]). Nothing evens the finished track out after that, as the render job does in
//! boxing: the blows are meant to stand out.

use std::panic::{AssertUnwindSafe, catch_unwind};

use bf_barfight::kit::{Form, Landing, Level};
use bf_barfight::world::StatusKind;
use bf_barfight::time::{VICTORY_BARS, victory_bar};
use bf_barfight::{BarError, Match, Play, Setup, Side};
use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, Game};
use bf_core::grid::Grid;
use bf_core::recording::{Array, RECORDING_FORMAT, Recording, Source};
use bf_core::show::Show;
use bf_picture::page::OpeningTimes;
use bf_sound::Bed;
use bf_sound::heard;
use bf_sound::master::Soundtrack;
use bf_sound::music::bar::{BarScore, BarTurn, Blow, Force, Moment, Tail, What, score_bar};
use bf_sound::music::blow::Weight;
use bf_sound::music::{MusicCtx, fighter_bus};
use bf_sound::polish::blows::{KIT, STRIKES};

use crate::composer2::strikes::Call;
use crate::error::ContentError;
use crate::registry::name_status;
use crate::soundtrack::{SoundBuild, make_parts, panic_text, player, theme_of};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2};

/// When the match gets loud, seconds: the turns that aim from here on play at 1, from the second on at 2.
const LOUD_AT: [f64; 2] = [34.0, 42.0];

/// The instruments whose blow is a light tap, and those whose blow has a boom under it ([`Weight`]); every other's is
/// a middling one. By the instrument, so that a harp and a tuba are never one sound.
const LIGHT: [&str; 11] = [
    "FLUTE",
    "PICCOLO",
    "CLARINET",
    "OBOE",
    "ENGLISH HORN",
    "SOPRANO SAX",
    "SOPRILLO SAX",
    "VIOLIN",
    "HARP",
    "UKULELE",
    "MARIMBA",
];
const HEAVY: [&str; 15] = [
    "BASS TRUMPET",
    "TROMBONE",
    "TUBA",
    "SOUSAPHONE",
    "OPHICLEIDE",
    "CONTRABASS CLARINET",
    "CONTRABASSOON",
    "BARI SAX",
    "BASS SAX",
    "SUB-CONTRABASS SAX",
    "CONTRABASS",
    "OCTOBASS",
    "BASS DRUM",
    "TIMPANI",
    "ORGAN",
];

/// How heavy the instrument of `fighter` strikes.
pub fn weight(fighter: &str) -> Weight {
    if LIGHT.contains(&fighter) {
        Weight::Light
    } else if HEAVY.contains(&fighter) {
        Weight::Heavy
    } else {
        Weight::Middle
    }
}

/// What the music reads of a match: a recording of boxing's shape, the show and the turns.
#[derive(Clone, Debug)]
pub struct BarSound {
    pub rec: Recording,
    pub show: Show,
    pub score: BarScore,
    /// The turns' attacks, one for each turn of the score: `None` where nothing was fired.
    pub calls: Vec<Option<Call>>,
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
        let mut grid = Grid::with_fight_bar(m.clock.bpm, fight_bar(m));
        if grid.n_bars != m.clock.bars as usize || (grid.bar - m.clock.bar).abs() > 1e-9 {
            return Err(ContentError::Sound(format!(
                "the match's clock ({} bars of {:.4} s) is not a video's at its tempo ({} of {:.4} s)",
                m.clock.bars, m.clock.bar, grid.n_bars, grid.bar
            )));
        }
        let victory = victory_bar(t_ko, &m.clock);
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
        let calls = (0..m.turns.len()).map(|k| Call::of(m, k)).collect();
        Ok(BarSound {
            rec,
            show,
            score,
            calls,
        })
    }
}

/// The bar the match's music fights from: the first turn's aim (0 where the video starts in it, 1 where the line-up has
/// a bar of its own before it).
fn fight_bar(m: &Match) -> usize {
    m.turns.first().map_or(1, |t| bar_of(m, t.t_aim))
}

/// The bar of the clock of `m` that starts at `t`.
fn bar_of(m: &Match, t: f64) -> usize {
    (t / m.clock.bar).round().max(0.0) as usize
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
    let turns = (0..m.turns.len())
        .map(|k| {
            let t = &m.turns[k];
            let call = Call::of(m, k);
            let level = match &t.play {
                Play::Shot | Play::Open => Some(0),
                Play::Special { level, .. } => Some(match level {
                    Level::Lv2 => 1,
                    Level::Lv3 => 2,
                    Level::Low => 3,
                }),
                Play::Lost | Play::Over => None,
            };
            BarTurn {
                side: t.side.index() as u8,
                aim_bar: bar_of(m, t.t_aim),
                level,
                // the first special of its level on a side, and every last resort
                event: level == Some(3)
                    || (level.is_some_and(|l| l > 0) && call.as_ref().is_some_and(|c| c.before == 0)),
                through: call.as_ref().is_some_and(Call::through),
                bounces: call.as_ref().map_or(Vec::new(), |c| {
                    let bounces = c.flight == bf_barfight::kit::Flight::Bank;
                    let at = c.corners.iter().filter(|_| bounces);
                    at.map(|b| t.t_one + b * m.clock.bar / 4.0).collect()
                }),
                tail: call.as_ref().map_or(Tail::Dry, tail),
                blows: blows(m, t, call.as_ref()),
                loud: LOUD_AT.iter().filter(|&&at| t.t_aim >= at - 1e-6).count() as u8,
                ramp: ramp(t.n),
            }
        })
        .collect();
    BarScore {
        bar: m.clock.bar,
        n_bars: m.clock.bars as usize,
        lineup,
        weights: [0, 1].map(|k| weight(&m.names[k])),
        turns,
        moments: moments(m),
        ko: m.t_ko.zip(m.winner).map(|(t, w)| (t, w.index() as u8)),
        victory: None,
    }
}

/// How the blow of `call` rings on.
fn tail(call: &Call) -> Tail {
    match (call.form, call.landing) {
        (Some(Form::BigRing), _) => Tail::Roll(2.0),
        (Some(Form::Giant), _) => Tail::Roll(1.0),
        (Some(Form::Trap), _) | (None, Landing::Sticky) => Tail::Ticks,
        (Some(Form::Shield | Form::Freeze), _) => Tail::Choked,
        (Some(Form::Cover), _) | (None, Landing::MakesCover) => Tail::Written,
        (None, Landing::Area { r }) => Tail::Roll(if r > 50.0 { 1.0 } else { 0.5 }),
        (None, Landing::Dig) => Tail::Buried,
        _ => Tail::Dry,
    }
}

/// What lands in the turn `t` of `m`, which fires `call`: one blow a moment, however many balls are struck then. A shot
/// that reaches only cover strikes it; a special that strikes nobody (a dome, a wall, a healing) still falls on the one.
fn blows(m: &Match, t: &bf_barfight::Turn, call: Option<&Call>) -> Vec<Blow> {
    let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let side = |ball: usize| m.balls.get(ball).map_or(t.side, |b| b.side).index() as u8;
    let mut out: Vec<Blow> = Vec::new();
    for h in &t.hits {
        let left = h.from_turn != t.n;
        let force = if left { Force::GoesOff } else { Force::Again };
        let blow = match out.iter_mut().find(|b| same(b.t, h.t)) {
            Some(b) => b,
            None => {
                out.push(Blow {
                    t: h.t,
                    force,
                    by: side(h.by),
                    pops: 0,
                    dome: true,
                });
                out.last_mut().expect("just pushed")
            }
        };
        blow.pops += u8::from(h.popped);
        blow.dome &= h.shielded;
    }
    for b in &t.bites {
        if !out.iter().any(|o| same(o.t, b.t)) {
            out.push(Blow {
                t: b.t,
                force: Force::Cover,
                by: t.side.index() as u8,
                ..Blow::default()
            });
        }
    }
    let special = matches!(t.play, Play::Special { .. });
    if special && !out.iter().any(|o| o.t > t.t_one - 1e-6) {
        out.push(Blow {
            t: t.t_one,
            by: t.side.index() as u8,
            ..Blow::default()
        });
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    // the shot's first blow on a ball is the blow; a thing that sticks saves half of it up
    let sticks = call.is_some_and(|c| tail(c) == Tail::Ticks);
    if let Some(first) = out.iter_mut().find(|b| b.force == Force::Again) {
        first.force = if sticks { Force::Sticks } else { Force::Full };
    }
    out
}

/// The small moments of the match `m`: specials that are ready, balls that freeze and thaw, and the lead changing
/// sides.
fn moments(m: &Match) -> Vec<Moment> {
    let mut out: Vec<Moment> = m
        .unlocks
        .iter()
        .map(|u| Moment {
            t: u.t,
            what: match u.level {
                Level::Low => What::Low(u.side.index() as u8),
                _ => What::Ready(u.side.index() as u8),
            },
        })
        .collect();
    for s in m.turns.iter().flat_map(|t| &t.status) {
        let what = match s.what {
            StatusKind::Frozen => What::Frozen,
            StatusKind::Thawed => What::Thawed,
            _ => continue,
        };
        out.push(Moment { t: s.t, what });
    }
    let mut leads: Option<bool> = None;
    for t in &m.turns {
        let total = |side: Side| -> f64 {
            let balls = m.balls.iter().zip(&t.hp);
            balls.filter(|(b, _)| b.side == side).map(|(_, hp)| hp.max(0.0)).sum()
        };
        let (a, b) = (total(Side::A), total(Side::B));
        if (a - b).abs() < 1.0 {
            continue;
        }
        if leads.is_some_and(|was| was != (a > b)) {
            out.push(Moment {
                t: t.t_one,
                what: What::Lead,
            });
        }
        leads = Some(a > b);
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    out
}

/// The match `m` as a recording of boxing's shape on `grid` (the fight from the first aim): the two sides' HP, a
/// tenth of their totals, at every frame up to the K.O. (a turn's hits taking it down as they land, the turn's end
/// setting it to the turn's own count); their levels there, 1 and then 2 and 3 once their LV2 and LV3 specials are
/// ready (the SYNTH's notes take their waveform from its level); a `hit` event for every hit of one side on the other
/// (its damage a tenth of the ball's, of the kind the fighter's idiom sheet reads as its ordinary attack); the `ko`
/// event.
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
    let mut lv = Vec::with_capacity(frames * 2);
    let mut at = 0;
    let mut cur = first;
    for i in 0..frames {
        let t = grid.t_fight + i as f64 / fps;
        while at < steps.len() && steps[at].0 <= t + 1e-9 {
            cur = steps[at].1;
            at += 1;
        }
        hp.extend(cur.map(|v| v.max(0.0) / 10.0));
        lv.extend([Side::A, Side::B].map(|side| {
            let ready = |level| (m.unlocks.iter()).any(|u| u.side == side && u.level == level && u.t <= t + 1e-9);
            1 + i64::from(ready(Level::Lv2)) + i64::from(ready(Level::Lv3))
        }));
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
        arrays: [
            (
                "HP".to_string(),
                Array::F64 {
                    shape: vec![frames, 2],
                    data: hp,
                },
            ),
            (
                "LV".to_string(),
                Array::I64 {
                    shape: vec![frames, 2],
                    data: lv,
                },
            ),
        ]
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

/// The band that plays the Bar Fight `ff` under `theme` (its theme): the theme's Composed bed, drawing on the music
/// seed, whatever the file's arrangement says.
///
/// # Errors
/// The theme's options in the file are not its own, or the bed cannot be made.
fn band(theme: &Theme, ff: &FightFile) -> Result<Box<dyn Bed>, ContentError> {
    theme.bed_with(
        themes::COMPOSED,
        &theme.options_of(ff)?,
        Vec::new(),
        ff.music.music_seed,
    )
}

/// When the music of the match `m` under `ff` plays its opening bar: each ball's note in turn order, then VS, as
/// Composer 2 plays them through the band's swing ([`composer2::turns::opening_times`]); what the line-up card
/// shows each note and VS at ([`bf_picture::page::BarArt::opening`]). It needs no K.O.: the opening is the same
/// whatever the match does after it.
///
/// # Errors
/// As [`build_bar_soundtrack`], for the fight file alone (no Bar Fight, an unknown or unported theme, options the
/// theme does not have).
pub fn bar_opening(m: &Match, ff: &FightFile) -> Result<OpeningTimes, ContentError> {
    let theme = bar_theme(ff)?;
    let bed = band(theme, ff)?;
    let grid = Grid::with_fight_bar(m.clock.bpm, fight_bar(m));
    let clock = composer2::performer::Clock {
        s16: grid.s16,
        swung: &|s| bed.swung(s),
    };
    Ok(composer2::turns::opening_times(&bar_score(m), &clock))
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
    let bed = band(theme, ff)?;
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
        let strikes = composer2::turns::write_turns(theme.name, &mut build.ctx, &sound.score, &sound.calls, &|s| {
            bed.swung(s)
        })?;
        let parts = [build.sounds[0].as_ref(), build.sounds[1].as_ref()];
        // the parts are made as the kit makes them, side A's first
        make_parts(&build.ctx, parts)?;
        let (mix, late) = score_bar(&build.ctx, build.bed.as_ref(), parts, &sound.score, &strikes)?;
        build
            .master_late(&mix, &late)
            .ok_or_else(|| ContentError::Sound("a Bar Fight is mastered as a Composed fight".to_string()))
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
        let laid_on = name == KIT || STRIKES.contains(&name.as_str());
        if name != "solo" && !laid_on && !buses.contains(name) {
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
    use std::sync::Arc;

    use super::*;
    use bf_core::fightfile::BarSettings;
    use bf_sound::music::Samples;
    use bf_sound::music::layers::{CRASH, Instrument, KICK, LayeredBed, SNARE};
    use bf_sound::music::player::part_note;
    use bf_sound::voice::engine2::play::Play as Note;
    use bf_sound::{Bed, Mix};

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

    /// The parts read each side's level as boxing records it: 1, then 2 and 3 from the frames at which its LV2 and LV3
    /// specials are ready.
    #[test]
    fn the_recording_has_each_sides_level() {
        let m = ko_match(&bar_file(3), 1);
        let sound = BarSound::of(&m).expect("the match's sound");
        let Some(Array::I64 { shape, data }) = sound.rec.arrays.get("LV") else {
            panic!("no levels");
        };
        let grid = &sound.show.grid;
        assert_eq!(shape[1], 2);
        assert_eq!(shape[0], data.len() / 2);
        for (i, now) in data.chunks(2).enumerate() {
            let t = grid.t_fight + i as f64 / f64::from(grid.fps);
            for side in [Side::A, Side::B] {
                let ready = |level| {
                    let when = m.unlocks.iter().find(|u| u.side == side && u.level == level);
                    when.expect("a K.O. in the window comes after LV3").t
                };
                let level = match t + 1e-9 {
                    t if t < ready(Level::Lv2) => 1,
                    t if t < ready(Level::Lv3) => 2,
                    _ => 3,
                };
                assert_eq!(now[side.index()], level, "{side:?} at {t} s");
            }
        }
    }

    /// Every fighter a Bar Fight offers can play its tune: a written note of each sounds, in the part's own sound where
    /// it has one (the SYNTH's take the waveform of its level). The hard hits are for a K.O. soon.
    #[test]
    fn every_fighter_plays_its_written_notes() {
        let names = crate::offered(Game::BarFight);
        let mut silent = Vec::new();
        for pair in names.chunks(2) {
            let mut ff = crate::starter(pair[0], pair.last().expect("a name")).expect("a starter");
            ff.game = Game::BarFight;
            ff.tempo_bpm = 118.0;
            ff.handicap = vec![2.0, 2.0];
            let m = (1..100)
                .map(|seed| bar_match(&ff, seed).expect("a Bar Fight"))
                .find(|m| m.winner.is_some())
                .expect("a K.O.");
            let sound = BarSound::of(&m).expect("the match's sound");
            let build = bar_context(&sound, &ff).expect("its parts");
            let note = Note::plain(60.0, 0.3, 0.7);
            for part in &build.sounds {
                match part_note(&build.ctx, part.as_ref(), &note, 0.4, 5.0, false) {
                    Ok((x, _)) if x.iter().any(|v| v.abs() > 1e-4) => {}
                    Ok(_) => silent.push(format!("{}: silence", part.name(&build.ctx))),
                    Err(e) => silent.push(e.to_string()),
                }
            }
        }
        assert!(silent.is_empty(), "{silent:#?}");
    }

    /// An instrument whose every note is four samples of its MIDI note, whatever its length and strength: where
    /// notes start, a bus's sample is the sum of their notes.
    struct Midi;

    impl Instrument for Midi {
        fn strike(&self, _: &MusicCtx, midi: i32, _: f64, _: f64) -> Samples {
            Ok(vec![f64::from(midi); 4])
        }
    }

    /// The big top's Composed band (its layers' kinds and ranges, its table, its groove's patterns and its 4 ms
    /// push) on its own instruments, or with `midi` on [`Midi`] notes at gain 1, centred. Every layer plays on a bus
    /// of its own name, so what each one plays is read off its bus.
    fn big_top_by_layer(midi: bool) -> LayeredBed {
        use crate::themes::big_top::{BigTopClassic, layers};
        let mut band = layers::layers();
        for l in &mut band {
            l.bus = l.name;
            if midi {
                (l.inst, l.gain, l.pan) = (Arc::new(Midi), 1.0, 0.0);
            }
        }
        LayeredBed::new(Box::new(BigTopClassic::new()), band, layers::TABLE, Vec::new(), 1)
            .and_then(|bed| bed.with_groove(&layers::GROOVE))
            .expect("the big top's band")
    }

    /// The big top's layers that its fight's groove leaves out: they come in only after the K.O., for the victory and
    /// the build into frame 0.
    const NOT_IN_THE_FIGHT: [&str; 4] = ["tambourine", "roll", "oom", "riser"];

    /// A Bar Fight under the big top: the fight file, and the music's reading of a match of it.
    fn big_top_match() -> (FightFile, BarSound) {
        let ff = bar_file(3);
        assert_eq!(ff.music.theme, "big_top");
        let m = ko_match(&ff, 1);
        let sound = BarSound::of(&m).expect("the match's sound");
        (ff, sound)
    }

    /// The match's score with `turns` in place of its own, and no K.O.
    fn with_turns(sound: &BarSound, turns: Vec<BarTurn>) -> BarScore {
        BarScore {
            turns,
            ko: None,
            victory: None,
            ..sound.score.clone()
        }
    }

    /// `bed`'s part of the match `score`.
    fn band(bed: &LayeredBed, ctx: &MusicCtx, score: &BarScore) -> Mix {
        let mut mix = Mix::new(ctx.show.grid.dur + bf_sound::score::MIX_ROOM);
        bed.play_bar_fight(ctx, &mut mix, score).expect("the band");
        mix
    }

    /// The [`Midi`] notes that start on bus `bus` from `t0` up to `t1`: each start, seconds, and the sum of the
    /// notes that start there.
    fn onsets(mix: &Mix, bus: &str, t0: f64, t1: f64) -> Vec<(f64, i32)> {
        let Some(x) = mix.bus(bus) else {
            return Vec::new();
        };
        // a centred note's share in the left channel
        let unit = bf_core::dmath::cos(bf_core::dmath::PI / 4.0);
        let i0 = ((t0 * bf_sound::SRF).round() as usize).max(1);
        let i1 = ((t1 * bf_sound::SRF).round() as usize).min(x.len());
        (i0..i1)
            .filter(|&i| x[i][0] != 0.0 && x[i - 1][0] == 0.0)
            .map(|i| (i as f64 / bf_sound::SRF, (x[i][0] / unit).round() as i32))
            .collect()
    }

    /// The notes that start on bus `bus` of `with` and not of `without`, from `t0` up to `t1`, as [`onsets`] reads
    /// them.
    fn added(with: &Mix, without: &Mix, bus: &str, t0: f64, t1: f64) -> Vec<(f64, i32)> {
        let (Some(a), Some(b)) = (with.bus(bus), without.bus(bus)) else {
            return Vec::new();
        };
        let mut diff = Mix::new(with.dur());
        *diff.bus_mut(bus) = a.iter().zip(b).map(|(a, b)| [a[0] - b[0], a[1] - b[1]]).collect();
        onsets(&diff, bus, t0, t1)
    }

    /// The big top's band rests a beat after each pop, judged where its notes are written: nothing of its groove
    /// sounds in the rest though its push moves notes up to 4 ms either way (only the hit's own kick and snare, on
    /// the hit), and around the rest it plays every note as it would have, back on the beat after.
    #[test]
    fn big_top_rests_a_beat_after_a_pop() {
        let (ff, sound) = big_top_match();
        let build = bar_context(&sound, &ff).expect("the context");
        let ctx = &build.ctx;
        let grid = &ctx.show.grid;
        let (one, beat) = (grid.bar_t(4.0), grid.beat);
        // turn 2: popping hits on the hit bar's one and on its beat 3, where the band writes its kick, bass, organ
        // and glockenspiel
        let pops = vec![one, one + grid.bar / 2.0];
        let turn = |pops: Vec<f64>| BarTurn {
            side: 1,
            aim_bar: 3,
            hits: vec![one, one + grid.bar / 2.0],
            pops,
            ..BarTurn::default()
        };
        let bed = big_top_by_layer(true);
        let popped = band(&bed, ctx, &with_turns(&sound, vec![turn(pops.clone())]));
        let whole = band(&bed, ctx, &with_turns(&sound, vec![turn(Vec::new())]));
        let push = layers_push();
        let in_a_rest = |t: f64| pops.iter().any(|&p| p - push <= t && t < p + beat - push);
        for (name, _) in bed.layer_kinds() {
            let (from, to) = (grid.bar_t(2.0), grid.bar_t(6.0));
            let (p_notes, w_notes) = (onsets(&popped, name, from, to), onsets(&whole, name, from, to));
            let rested: Vec<(f64, i32)> = p_notes.iter().copied().filter(|&(t, _)| in_a_rest(t)).collect();
            if name == "drums" {
                // the kit: the hits alone
                assert_eq!(rested.len(), pops.len(), "{name}: {rested:?}");
                for ((t, m), p) in rested.iter().zip(&pops) {
                    assert!((t - p).abs() < 1e-4 && *m == KICK + SNARE, "{name}: {rested:?}");
                }
            } else {
                assert!(rested.is_empty(), "{name} sounds in a rest: {rested:?}");
            }
            let outside = |notes: &[(f64, i32)]| -> Vec<(f64, i32)> {
                notes.iter().copied().filter(|&(t, _)| !in_a_rest(t)).collect()
            };
            assert_eq!(outside(&p_notes), outside(&w_notes), "{name} around the rests");
        }
        // the rests are not empty of the band without the pops, and the band is back on the beat after each
        for p in &pops {
            let (from, to) = (p - push, p + beat - push);
            let written = ["drums", "bass", "glock"]
                .iter()
                .filter(|b| !onsets(&whole, b, from, to).is_empty());
            assert_eq!(written.count(), 3, "the band writes nothing in the rest at {p}");
            let back = ["drums", "pah", "glock"].map(|b| onsets(&popped, b, p + beat - push, p + beat + push));
            assert!(
                back.iter().all(|n| !n.is_empty()),
                "not back after the rest at {p}: {back:?}"
            );
        }
    }

    /// The most the big top's groove moves a note, seconds, and a millisecond more.
    fn layers_push() -> f64 {
        crate::themes::big_top::layers::GROOVE.push_ms / 1000.0 + 1e-3
    }

    /// A special's band hits are the big top's band hits under an ability in boxing: on the one after stop time
    /// and on each later hit, a crash and a kick on the kit and the calliope's chord ("pah"), the table's `ability`
    /// layers; no other layer, so no bass drum is stacked on the "oom" or roll and no chord is put in the bass.
    #[test]
    fn big_top_band_hits_on_its_ability_layers() {
        let (ff, sound) = big_top_match();
        let build = bar_context(&sound, &ff).expect("the context");
        let ctx = &build.ctx;
        let grid = &ctx.show.grid;
        let one = grid.bar_t(4.0);
        let later = one + 3.0 * grid.bar / 8.0;
        let turn = |special: bool, hits: Vec<f64>| BarTurn {
            side: 1,
            aim_bar: 3,
            special,
            hits,
            ..BarTurn::default()
        };
        let score = |special, hits| with_turns(&sound, vec![turn(special, hits)]);
        let (from, to) = (one - 1e-3, grid.bar_t(6.0));
        let pah = |t: f64| -> i32 {
            let chord = ctx.harmony.chord_at(t + 1e-6).to_string();
            let tones = ctx.harmony.chord_tones(59, 73, &chord).expect("the pah's chord");
            tones.into_iter().take(4).sum()
        };
        let bed = big_top_by_layer(true);
        // on the one: the special against a plain shot (the aim bar's notes are short and end before the one)
        let special = band(&bed, ctx, &score(true, vec![one]));
        let plain = band(&bed, ctx, &score(false, vec![one]));
        // a later hit: the special with it against the special without it
        let two = band(&bed, ctx, &score(true, vec![one, later]));
        for (name, _) in bed.layer_kinds() {
            let on_one = added(&special, &plain, name, from, to);
            let on_later = added(&two, &special, name, from, to);
            let (want_one, want_later) = match name {
                "drums" => (vec![(one, CRASH + KICK)], vec![(later, KICK + SNARE + CRASH + KICK)]),
                "pah" => (vec![(one, pah(one))], vec![(later, pah(later))]),
                _ => (Vec::new(), Vec::new()),
            };
            for (got, want, what) in [(on_one, want_one, "the one"), (on_later, want_later, "the later hit")] {
                assert_eq!(got.len(), want.len(), "{name} on {what}: {got:?}");
                for ((t, m), (wt, wm)) in got.iter().zip(&want) {
                    assert!(
                        (t - wt).abs() < 1e-4 && m == wm,
                        "{name} on {what}: {got:?}, not {want:?}"
                    );
                }
            }
        }
        // the same with the big top's own instruments: the later hit changes no layer but the kit and the pah
        let bed = big_top_by_layer(false);
        let (one_hit, two_hits) = (
            band(&bed, ctx, &score(true, vec![one])),
            band(&bed, ctx, &score(true, vec![one, later])),
        );
        for (name, _) in bed.layer_kinds() {
            if name != "drums" && name != "pah" {
                assert_eq!(one_hit.bus(name), two_hits.bus(name), "{name} plays the band's hit");
            }
        }
    }

    /// The low sting sounds where a side unlocks its low special, also when the unlocking hit pops a ball and the
    /// band rests around it: a kick, the bass's root and the lowest chord tone of each other layer of the fight's
    /// groove, and nothing of the layers the fight leaves out.
    #[test]
    fn big_top_stings_through_a_pop() {
        let (ff, sound) = big_top_match();
        let build = bar_context(&sound, &ff).expect("the context");
        let ctx = &build.ctx;
        let grid = &ctx.show.grid;
        let one = grid.bar_t(4.0);
        let unlock = one + 3.0 * grid.bar / 8.0;
        let turn = |low_sting| BarTurn {
            side: 0,
            aim_bar: 3,
            hits: vec![one, unlock],
            pops: vec![unlock],
            low_sting,
            ..BarTurn::default()
        };
        let bed = big_top_by_layer(true);
        let stung = band(&bed, ctx, &with_turns(&sound, vec![turn(Some(unlock))]));
        let plain = band(&bed, ctx, &with_turns(&sound, vec![turn(None)]));
        let chord = ctx.harmony.chord_at(unlock + 1e-6).to_string();
        let lowest = |lo: i32, hi: i32| -> i32 {
            let tones = ctx.harmony.chord_tones(lo, hi, &chord).expect("the chord's tones");
            tones.into_iter().min().expect("a tone")
        };
        let root = |lo: i32, hi: i32| -> i32 {
            let tones = ctx.harmony.chord_tones(lo, hi, &chord).expect("the chord's tones");
            bf_sound::music::layers::root_first(tones, &chord)[0]
        };
        for (name, _) in bed.layer_kinds() {
            let got = added(&stung, &plain, name, 0.0, grid.dur);
            let want = match name {
                "drums" => Some(KICK),
                "bass" => Some(root(40, 51)),
                "pah" => Some(lowest(59, 73)),
                "organ" => Some(lowest(52, 66)),
                "glock" => Some(lowest(76, 91)),
                _ => None,
            };
            match want {
                Some(m) => assert!(
                    got.len() == 1 && (got[0].0 - unlock).abs() < 1e-4 && got[0].1 == m,
                    "{name}: {got:?}, not {m} at {unlock}"
                ),
                None => {
                    assert!(NOT_IN_THE_FIGHT.contains(&name), "{name} is in the fight");
                    assert!(got.is_empty(), "{name} stings: {got:?}");
                }
            }
        }
    }

    /// The line-up card shows each ball's note and VS when the music sounds them (design 7, OP1): a swinging band
    /// sounds an off-beat note late, and [`bar_opening`] has it as late, for every team size. Straight sixteenths
    /// would show the swung notes early (here by up to 72 ms), so the test also checks that these bands swing them.
    #[test]
    fn the_card_hears_the_swing() {
        let mut most = 0.0f64;
        for theme in ["heist", "hot_jazz", "noir_jazz", "second_line"] {
            for balls in 1..=4 {
                let mut ff = bar_file(balls);
                ff.music.theme = theme.into();
                let m = ko_match(&ff, 1);
                let shown = bar_opening(&m, &ff).expect("the opening");
                // the music as build_bar_soundtrack writes it, in the band's swing
                let sound = BarSound::of(&m).expect("the match's sound");
                let mut build = bar_context(&sound, &ff).expect("the context");
                let bed = build.bed.as_ref();
                composer2::turns::write_turns(theme, &mut build.ctx, &sound.score, &|s| bed.swung(s))
                    .expect("the turns");
                let written = build.ctx.written.as_ref().expect("a written score");
                let starts = |k: usize| -> Vec<f64> {
                    let part = written.parts.get(&sound.show.names[k]).expect("the side's part");
                    part.notes
                        .iter()
                        .map(|n| n.t)
                        .filter(|&t| t < sound.score.bar - 0.07)
                        .collect()
                };
                let heard = [starts(0), starts(1)];
                let mut want: Vec<(f64, usize)> = sound
                    .score
                    .lineup
                    .iter()
                    .zip(&shown.notes)
                    .map(|(&side, &t)| (t, usize::from(side)))
                    .collect();
                assert_eq!(want.len(), 2 * usize::from(balls), "{theme}, {balls} a side: {shown:?}");
                want.extend([(shown.vs, 0), (shown.vs, 1)]);
                for (t, k) in want {
                    assert!(
                        heard[k].iter().any(|&h| (h - t).abs() < 1e-9),
                        "{theme}, {balls} a side: the card shows side {k}'s note at {t:.4} s, the music plays {:?}",
                        heard[k]
                    );
                }
                let straight = OpeningTimes::straight(balls, m.clock.bar);
                for (s, t) in straight
                    .notes
                    .iter()
                    .chain([&straight.vs])
                    .zip(shown.notes.iter().chain([&shown.vs]))
                {
                    most = most.max(t - s);
                }
            }
        }
        assert!(most > 0.04, "no band swings the opening: at most {most:.4} s late");
    }
}
