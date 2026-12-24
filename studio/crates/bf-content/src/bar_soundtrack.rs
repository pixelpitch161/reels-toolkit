//! Bar Fight's soundtrack (design `docs/studio/2026-12-17-bar-fight-design.md` section 7): from a match and its fight
//! file to the mastered soundtrack, as [`crate::build_soundtrack`] makes boxing's.
//!
//! The music reads a match as it reads a boxing fight ([`BarSound`]): a recording of boxing's shape (each side's HP,
//! a tenth of its total so 1000 reads as boxing's 100, at every frame from the first aim to the K.O.; a `hit` event
//! for every hit of one side on the other; the `ko` event), a show whose times are the match's (its clock's bars,
//! the fight from the first aim, the clock's first bar after its lead-in, the two victory bars after the K.O., timed by [`victory_bar`] as the winner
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

use bf_barfight::kit::{Flight, Form, Landing, Level};
use bf_barfight::time::{VICTORY_AFTER, VICTORY_BARS, ko_turns, victory_bar};
use bf_barfight::world::StatusKind;
use bf_barfight::{BarError, HitKind, Match, Play, Setup, Side, Turn};
use bf_core::event::{Event, Value};
use bf_core::fightfile::{FightFile, Game};
use bf_core::grid::Grid;
use bf_core::recording::{Array, RECORDING_FORMAT, Recording, Source};
use bf_core::show::Show;
use bf_picture::page::OpeningTimes;
use bf_sound::Bed;
use bf_sound::master::Soundtrack;
use bf_sound::music::bar::{BarScore, BarTurn, Blow, Force, Moment, Replay, Tail, What, score_bar};
use bf_sound::music::blow::Weight;
use bf_sound::music::{MusicCtx, fighter_bus};

use crate::composer2::strikes::Call;
use crate::error::ContentError;
use crate::registry::name_status;
use crate::soundtrack::{SoundBuild, make_parts, panic_text, player, theme_of};
use crate::themes::{self, Theme};
use crate::{composed_parts, composer2};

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

/// How much heavier a later blow of a shot is than its first, where the first was only the start of it (a tap, then the
/// punch).
const HEAVIER: f64 = 1.5;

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
        let mut grid = Grid::with_fight_bar(m.clock.bpm, m.clock.lead as usize);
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
        score.clinks = clinks(m, victory);
        score.replay = replay(m, victory);
        let calls = (0..m.turns.len()).map(|k| Call::of(m, k)).collect();
        Ok(BarSound {
            rec,
            show,
            score,
            calls,
        })
    }
}

/// The turns of the match `m` as the score reads them (its `victory`, and what comes with it, is left to [`BarSound::of`]).
///
/// The line-up is each ball's side in the order the balls take their turns: the opening side's first, then turn
/// and turn about. A turn's ramp is its place on the technique ramp: 0 at the first turn, rising to 1 at the
/// third-to-last turn before the first turn of the K.O. window ([`ko_turns`]), then 1 through the K.O.
pub fn bar_score(m: &Match) -> BarScore {
    let ramp = |n: u32| match ko_turns(&m.clock).first() {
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
                Play::Shot => Some(0),
                Play::Special { level, .. } => Some(match level {
                    Level::Lv2 => 1,
                    Level::Lv3 => 2,
                    Level::Low => 3,
                }),
                Play::Lost | Play::Over => None,
            };
            BarTurn {
                side: t.side.index() as u8,
                aim_bar: m.clock.aim_bar(t.n) as usize,
                level,
                // the first special of its level on a side, and every last resort
                event: level == Some(3)
                    || (level.is_some_and(|l| l > 0) && call.as_ref().is_some_and(|c| c.before == 0)),
                through: call.as_ref().is_some_and(Call::through),
                knocks: call.as_ref().map_or(Vec::new(), |c| {
                    // (steps are the shooter's own notes)
                    let bounces = c.corners.iter().filter(|_| c.flight == Flight::Bank);
                    // (and an attack that is heard as itself has its gestures' knocks in its wind-up)
                    let gestures = c.gestures.iter().filter(|_| !c.heard());
                    let under_way = gestures.filter(|&&g| g > c.leaves + 0.05);
                    let at = bounces.chain(under_way);
                    at.map(|b| t.t_one + b * m.clock.bar / 4.0).collect()
                }),
                tail: call.as_ref().map_or(Tail::Dry, tail),
                under: call.as_ref().map_or(0.0, Call::under),
                blows: blows(m, t, call.as_ref()),
                loud: t.loud,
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
        clinks: Vec::new(),
        victory: None,
        replay: None,
    }
}

/// When the winners' glasses meet in the two bars of victory from the bar `victory` on, seconds: two or three that are
/// left lean together on every second beat, and their rims touch in the middle of it (as the picture's
/// `page::pose::clinks` has it). One alone has nobody to clink with, four do not reach each other.
fn clinks(m: &Match, victory: usize) -> Vec<f64> {
    // (the last turn knows who is left)
    let hp = m.turns.last().map_or(&[][..], |t| &t.hp);
    let left = (m.balls.iter().zip(hp)).filter(|(b, hp)| m.winner == Some(b.side) && **hp > 0.0);
    if !(2..=3).contains(&left.count()) {
        return Vec::new();
    }
    let beat = m.clock.bar / 4.0;
    let from = 4 * victory;
    // (the winners start to cheer a beat into it)
    let beats = (from + 1..from + 4 * VICTORY_BARS).filter(|n| n % 2 == 1);
    beats.map(|n| (n as f64 + 0.5) * beat).collect()
}

/// Where the picture shows the last blow once more (`bf_picture::page::replay`): so many beats after the winners' headline,
/// for so many beats, the first of these that fits.
const ROOMS: [(f64, f64); 4] = [(4.0, 8.0), (4.0, 6.0), (4.0, 4.0), (3.0, 4.0)];
/// How many beats the winners' photo lies there after it at the least; how many before it the picture is the present again.
const PHOTO: f64 = 2.0;
const BACK: f64 = 0.5;
/// How long the ask after that has to be on the screen, seconds, and the beat of the last bar that ends it
/// (`bf_picture::page::cards`).
const ASKED_FOR: f64 = 3.0;
const FILLS_AT: f64 = 3.0;

/// When the picture shows the K.O. of `m` once more, its victory in the bar `victory`: reckoned as the picture reckons it.
/// `None` where the match ends too late for it.
fn replay(m: &Match, victory: usize) -> Option<Replay> {
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let last = f64::from(m.clock.bars.saturating_sub(1)) * bar;
    let won = (victory as f64 * bar).max(m.t_ko? + VICTORY_AFTER * bar);
    let by = last + FILLS_AT * beat - ASKED_FOR + 1e-6;
    let fits = |&(after, long): &(f64, f64)| won < last && won + (after + long + PHOTO) * beat <= by;
    let (after, long) = ROOMS.into_iter().find(fits)?;
    let from = won + after * beat;
    let back = from + long * beat;
    Some(Replay {
        from,
        to: back - BACK * beat,
        again: from + long / 2.0 * beat,
        back,
    })
}

/// How the blow of `call` rings on.
fn tail(call: &Call) -> Tail {
    match (call.form, call.landing) {
        (Some(Form::BigRing), _) => Tail::Roll(2.0),
        (Some(Form::Giant), _) => Tail::Roll(1.0),
        // (what waits on a ball ticks there, unless its show has something better)
        _ if waits(call) && call.acts() => Tail::Dry,
        _ if waits(call) => Tail::Ticks,
        (Some(Form::Shield | Form::Freeze), _) => Tail::Choked,
        (Some(Form::Cover), _) | (None, Landing::MakesCover) => Tail::Written,
        (None, Landing::Area { r }) => Tail::Roll(if r > 50.0 { 1.0 } else { 0.5 }),
        (None, Landing::Dig) => Tail::Buried,
        _ => Tail::Dry,
    }
}

/// Whether what `call` lands stays on its ball and goes off a bar later.
fn waits(call: &Call) -> bool {
    matches!(
        (call.form, call.landing),
        (Some(Form::Trap), _) | (None, Landing::Sticky)
    )
}

/// What lands in the turn `t` of `m`, which fires `call`: one blow a moment, however many balls are struck then. A shot
/// that reaches only cover strikes it; a special that strikes nobody (a dome, a wall, a healing) still falls on the one.
fn blows(m: &Match, t: &Turn, call: Option<&Call>) -> Vec<Blow> {
    let same = |a: f64, b: f64| (a - b).abs() < 1e-6;
    let side = |ball: usize| m.balls.get(ball).map_or(t.side, |b| b.side).index() as u8;
    // each with the most any ball takes of it
    let mut out: Vec<(Blow, f64)> = Vec::new();
    for h in &t.hits {
        // (a record written before the kinds were kept has the turn alone to tell what was left earlier)
        let force = match h.kind {
            HitKind::Own if h.from_turn != t.n => Force::GoesOff,
            kind => force(kind),
        };
        let blow = Blow {
            t: h.t,
            force,
            by: side(h.by),
            pops: 0,
            dome: true,
            shells: 0,
        };
        let at = out.iter().position(|(b, _)| same(b.t, h.t)).unwrap_or(out.len());
        if at == out.len() {
            out.push((blow, 0.0));
        }
        let (b, worth) = &mut out[at];
        if strength(force) > strength(b.force) {
            (b.force, b.by) = (force, blow.by);
        }
        // (a ball that is knocked out of its burst glass to another place sounds as one that goes)
        let knocked = t.knocks.iter().any(|k| k.ball == h.ball && same(k.t, h.t));
        b.pops += u8::from(h.popped || knocked);
        b.dome &= h.shielded;
        *worth = worth.max(h.full);
    }
    let own = Blow {
        t: t.t_one,
        by: t.side.index() as u8,
        ..Blow::default()
    };
    // (what a shot tears in passing is no blow)
    for b in t.bites.iter().filter(|b| !b.on_way) {
        if !out.iter().any(|(o, _)| same(o.t, b.t)) {
            let cover = Blow {
                t: b.t,
                force: Force::Cover,
                ..own
            };
            out.push((cover, 0.0));
        }
    }
    for s in t.status.iter().filter(|s| s.what == StatusKind::Shell) {
        if let Some((b, _)) = out.iter_mut().find(|(b, _)| same(b.t, s.t)) {
            b.shells += 1;
        }
    }
    let special = matches!(t.play, Play::Special { .. });
    if special && !out.iter().any(|(o, _)| o.t > t.t_one - 1e-6) {
        out.push((own, 0.0));
    }
    out.sort_by(|a, b| a.0.t.total_cmp(&b.0.t));
    // the shot's first blow is the blow, whatever reached the ball; or a later one it was only the start of
    let shots = |b: &Blow| b.t > t.t_one - 1e-6 && b.force != Force::Cover && b.by == own.by;
    if let Some(first) = out.iter().position(|(b, _)| shots(b)) {
        let heaviest =
            |i: &usize| shots(&out[*i].0) && out[*i].0.force == Force::Again && out[*i].1 > HEAVIER * out[first].1;
        let most = |a: &usize, b: &usize| out[*a].1.total_cmp(&out[*b].1).then(b.cmp(a));
        let main = (first + 1..out.len()).filter(heaviest).max_by(most).unwrap_or(first);
        // a thing that sticks saves half of it up
        let sticks = call.is_some_and(waits);
        out[main].0.force = if sticks { Force::Sticks } else { Force::Full };
        if main != first {
            out[first].0.force = Force::Again;
        }
    }
    out.into_iter().map(|(b, _)| b).collect()
}

/// What a hit is to the ear, by why the ball was hit; the heaviest or first of a shot is its full blow.
fn force(kind: HitKind) -> Force {
    match kind {
        HitKind::Own | HitKind::Piece | HitKind::Glance | HitKind::Jump => Force::Again,
        // (the other side's one blow of the turn)
        HitKind::ThrownBack => Force::Full,
        HitKind::Ring | HitKind::Splash => Force::Rolling,
        HitKind::FlyOn(_) => Force::FlyOn,
        HitKind::Chord(notes) => Force::Together(notes),
        HitKind::GoesOff => Force::GoesOff,
    }
}

/// Which of the hits that land at one moment gives the blow its sound: the highest.
fn strength(force: Force) -> u8 {
    match force {
        Force::Full => 6,
        Force::Again => 5,
        Force::FlyOn => 4,
        Force::Together(_) => 3,
        Force::GoesOff => 2,
        Force::Rolling | Force::Sticks => 1,
        Force::Cover => 0,
    }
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
    let grid = Grid::with_fight_bar(m.clock.bpm, m.clock.lead as usize);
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

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use bf_core::fightfile::BarSettings;
    use bf_sound::music::player::part_note;
    use bf_sound::voice::engine2::play::Play as Note;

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
            .find(|m| m.ko_turn.is_some_and(|n| ko_turns(&m.clock).contains(&n)))
            .expect("a K.O. in the window within 200 seeds")
    }

    /// The sound of a whole match, on its finished samples: -14 LUFS; every blow steps out of the breath before it, a
    /// special's out of silence; the shooter's own instrument leads it; the K.O. is the loudest moment and nothing is
    /// silent for long; each side stands 3 dB over the band in the groove; no two attacks strike alike.
    #[test]
    fn a_match_sounds_as_it_should() {
        let ff = bar_file(3);
        let m = ko_match(&ff, 1);
        let st = build_bar_soundtrack(&m, &ff).expect("the soundtrack");
        assert_eq!(st.master.len(), bf_sound::NA);
        let heard = crate::bar_heard(&m, &ff, &st).expect("what is heard");
        assert!((heard.lufs + 14.0).abs() <= 0.5 && heard.peak <= -0.95, "{heard:#?}");
        for turn in heard.turns.iter().filter(|t| !t.through) {
            let least = if turn.special || turn.ko { 18.0 } else { 8.0 };
            assert!(turn.step() >= least, "{turn:?}");
            assert!(turn.lead.is_some_and(|lead| lead > 0.0), "{turn:?}");
        }
        assert!(heard.ko_over > 0.0 && heard.silence <= 0.75, "{heard:#?}");
        for over in heard.over_band {
            let over = over.unwrap_or_else(|| panic!("a side never plays: {heard:#?}"));
            assert!((over - bf_sound::polish::OVER_BAND).abs() <= 1.5, "{heard:#?}");
        }
        assert!(heard.alike.is_none_or(|a| a.by < 0.6));
    }

    /// The last blow once more, on the finished samples: far away it is all softer; the blow is half as loud as the
    /// first time, and the loudest thing there but the boards; on the photo's beat the band is back.
    #[test]
    fn the_last_blow_sounds_once_more() {
        let ff = bar_file(3);
        // (a match that ends early enough to have it)
        let m = (1..100)
            .map(|seed| bar_match(&ff, seed).expect("a Bar Fight"))
            .find(|m| BarSound::of(m).is_ok_and(|sound| sound.score.replay.is_some()))
            .expect("a match that ends early enough");
        let st = build_bar_soundtrack(&m, &ff).expect("the soundtrack");
        let sound = BarSound::of(&m).expect("the music's match");
        let replay = sound.score.replay.expect("the last blow once more");
        let weighed = bf_sound::heard::k_weight(&st.master);
        let loud = |from: f64, to: f64| {
            let x = bf_sound::heard::span(&weighed, from, to);
            let sum: f64 = x.iter().flatten().map(|v| v * v).sum();
            -0.691 + 10.0 * bf_core::dmath::log10(sum / x.len() as f64 + 1e-12)
        };
        let (ko, beat) = (sound.show.t_ko, m.clock.bar / 4.0);
        let once_more = loud(replay.again, replay.again + 0.4) - loud(ko, ko + 0.4);
        assert!((-13.0..=-7.0).contains(&once_more), "{once_more:.1} dB beside the K.O.");
        let far = loud(replay.from + beat, replay.again - 0.02);
        assert!(
            loud(replay.again, replay.again + 0.4) > far + 2.0,
            "{far:.1} LUFS before it"
        );
        let back = loud(replay.back, replay.back + beat);
        assert!(back > far + 4.0, "{far:.1} LUFS, then {back:.1}");
    }

    /// The music has the last blow once more when the picture has it: its numbers are the picture's own, read in its
    /// sources (nobody outside the picture sees them); and every one of its moments is on a beat.
    #[test]
    fn the_replay_is_where_the_picture_has_it() {
        let replays = include_str!("../../bf-picture/src/page/replay.rs");
        let cards = include_str!("../../bf-picture/src/page/cards.rs");
        for (file, line) in [
            (replays, format!("const ROOMS: [(f64, f64); 4] = {ROOMS:?};")),
            (replays, format!("const PHOTO: f64 = {PHOTO:?};")),
            (replays, format!("const BACK: f64 = {BACK:?};")),
            (cards, format!("const ASKED_FOR: f64 = {ASKED_FOR:?};")),
            (cards, format!("const FILLS_AT: f64 = {FILLS_AT:?};")),
        ] {
            assert!(file.contains(&line), "the picture says no longer: {line}");
        }
        // (a match that ends too late has no room for it: in this fight, most do)
        let mut seen = 0;
        for (balls, seed) in (1..=4).flat_map(|balls| (1..40).map(move |seed| (balls, seed))) {
            let m = bar_match(&bar_file(balls), seed).expect("a Bar Fight");
            let Ok(sound) = BarSound::of(&m) else { continue };
            let Some(r) = sound.score.replay else { continue };
            seen += 1;
            let beat = m.clock.bar / 4.0;
            let on = |t: f64| (t / beat - (t / beat).round()).abs() < 1e-6;
            assert!(on(r.from) && on(r.again) && on(r.back), "seed {seed}: {r:?}");
            assert!(sound.show.t_ko + 4.0 * beat < r.from, "seed {seed}: {r:?}");
            assert!(
                r.from < r.again && r.again < r.to && r.to < r.back,
                "seed {seed}: {r:?}"
            );
            assert!(
                r.back + PHOTO * beat <= m.clock.bar * f64::from(m.clock.bars),
                "seed {seed}: {r:?}"
            );
        }
        assert!(seen > 4, "{seen} matches have it");
    }

    /// The master's list and what the listener is told of it are one: every blow of the match is a moment at which a
    /// ball or cover is struck, in time order, one a moment; a turn that fires a special always has its blow on the one.
    #[test]
    fn every_hit_has_one_blow() {
        for seed in 1..40 {
            let m = bar_match(&bar_file(3), seed).expect("a Bar Fight");
            let score = bar_score(&m);
            for (t, turn) in m.turns.iter().zip(&score.turns) {
                let times: Vec<f64> = turn.blows.iter().map(|b| b.t).collect();
                assert!(times.windows(2).all(|w| w[1] > w[0] + 1e-6), "turn {}: {times:?}", t.n);
                for h in &t.hits {
                    let here = turn.blows.iter().find(|b| (b.t - h.t).abs() < 1e-6);
                    let blow = here.unwrap_or_else(|| panic!("turn {}: a hit at {:.3} s has no blow", t.n, h.t));
                    assert!(blow.pops > 0 || !h.popped, "turn {}: a pop without its glass", t.n);
                }
                if turn.special() {
                    assert!(
                        times.iter().any(|x| (x - t.t_one).abs() < 1e-6),
                        "turn {}: {times:?}",
                        t.n
                    );
                }
            }
        }
    }

    /// In a duel a shell breaks with the blow that breaks it, and one alone has nobody to clink glasses with; two or three
    /// that are left clink four times in their two bars of victory, on the eighths their rims meet on.
    #[test]
    fn shells_break_and_winners_clink() {
        let mut broke = 0;
        let mut clinked = 0;
        for balls in [1, 3] {
            for seed in 1..30 {
                let m = bar_match(&bar_file(balls), seed).expect("a Bar Fight");
                let score = bar_score(&m);
                for (t, turn) in m.turns.iter().zip(&score.turns) {
                    let shells = t.status.iter().filter(|s| s.what == StatusKind::Shell).count();
                    let heard: usize = turn.blows.iter().map(|b| usize::from(b.shells)).sum();
                    assert_eq!(heard, shells, "seed {seed}, turn {}", t.n);
                    broke += shells;
                }
                let at = clinks(&m, 30);
                assert!(at.is_empty() || (balls > 1 && at.len() == 4), "seed {seed}: {at:?}");
                let eighth = m.clock.bar / 8.0;
                let on = |t: &f64| (t / eighth - (t / eighth).round()).abs() < 1e-6 && *t > 30.0 * m.clock.bar;
                assert!(at.iter().all(on), "seed {seed}: {at:?}");
                clinked += at.len();
            }
        }
        assert!(broke > 0 && clinked > 0, "{broke} shells, {clinked} clinks");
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
                let strikes =
                    composer2::turns::write_turns(theme, &mut build.ctx, &sound.score, &sound.calls, &|s| bed.swung(s))
                        .expect("the turns");
                let starts = |k: usize| -> Vec<f64> {
                    let all = strikes.notes[k].iter().map(|n| n.note.t);
                    all.filter(|&t| t < sound.score.bar - 0.07).collect()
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
