//! `ballfight specials [--only NAME] [--fights N] [--dmg X]`: listen to every fighter's special moves and list the
//! ones that make little or no sound (a dev tool of the fight rework,
//! `docs/studio/2026-12-08-fight-rework-ground-rules-design.md`: every special move plays noise or notes).
//!
//! The offered fighters are fought two by two, as a fight started in the app is (the starter fight of the pair,
//! the written-parts arrangement, the rework's ground rules). Under written parts the composer writes a fighter's
//! notes and the fighter's own part keeps to its special moves' sounds and its effects. So each fight's mix is
//! made three times: as it is, and once with each fighter's own part silent (`SoundBuild::with_stand_in`). What
//! differs between the two is exactly that fighter's own sounds, and what differs while a move runs is the move's
//! sound: for as long as the move's sound is written to last (`Reads::moves`, at least 0.4 s), or, for a move
//! whose sound comes with what it sets off (written as 0 s, or not written; column `its sound` says `later`),
//! until the fighter's next other move, 4 s at most.
//!
//! Levels are in dB against the level of the fighter's whole bus over the fight (the median of the times a move
//! was heard). `everyday` is the level of the fighter's own sounds away from its moves (hit effects and the like).
//! Verdicts: `silent` (under -30 dB), `faint` (under -15 dB), `cannot tell` (a later sound less than 3 dB
//! over `everyday`: the move may add nothing of its own), `ok`, `not heard` (no fight used it, against three opponents).

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_content::SoundBuild;
use bf_core::event::Value;
use bf_core::fightfile::{FightFile, Game, REWORK};
use bf_core::recording::Recording;
use bf_core::roster::FighterCfg;
use bf_core::show::Show;
use bf_sim::Setup;
use bf_sound::{Mix, SR};
use serde_json::json;

use crate::{Ctx, Done, Fail, num, say, say_json};

/// A move's sound is listened to for at least this long, and at most [`LONGEST`], in seconds.
const SHORTEST: f64 = 0.4;
const LONGEST: f64 = 2.5;
/// Under this against the fighter's own level, a move is silent; under [`FAINT_DB`], faint.
const SILENT_DB: f64 = -30.0;
const FAINT_DB: f64 = -15.0;
/// A move whose sound comes after its start is listened to until the fighter's next move, this long at most, in
/// seconds.
const LATER_SECS: f64 = 4.0;
/// A move whose sound comes later must stand this far over the fighter's everyday sounds to count as heard, in dB.
const OVER_DB: f64 = 3.0;
/// Who a fighter is fought against, as steps along the list of fighters: its pair first, then, while one of its
/// moves has not been heard, others.
const OPPONENTS: [usize; 3] = [1, 3, 7];
/// The most seeds tried for one pairing.
const MOST_SEEDS: u64 = 40;

#[derive(clap::Args)]
pub struct Args {
    /// Only this fighter (with the next one of the list as its opponent).
    #[arg(long, value_name = "NAME")]
    only: Option<String>,
    /// Fights with a K.O. listened to per pairing (more are fought until every move was heard, up to 40 seeds).
    #[arg(long, value_name = "N", default_value_t = 2)]
    fights: u64,
    /// Scale every hit by this (longer fights use more special moves).
    #[arg(long, value_name = "X", default_value_t = 0.6)]
    dmg: f64,
}

/// The levels one move was heard at, in dB against the fighter's own level.
type Heard = BTreeMap<(String, String), Vec<f64>>;

fn rms(x: &[[f64; 2]]) -> f64 {
    if x.is_empty() {
        return 0.0;
    }
    let sum: f64 = x.iter().map(|f| f[0] * f[0] + f[1] * f[1]).sum();
    (sum / (2 * x.len()) as f64).sqrt()
}

fn db(x: f64) -> f64 {
    20.0 * x.max(1e-9).log10()
}

fn median(xs: &[f64]) -> f64 {
    let mut v = xs.to_vec();
    v.sort_by(f64::total_cmp);
    if v.is_empty() { f64::NAN } else { v[v.len() / 2] }
}

/// A fighter's three moves, by the names its newest form shows them by (the names the fights here carry: the
/// reworked Horn's low move is FLASHOVER).
fn moves(f: &FighterCfg) -> [&str; 3] {
    let form = bf_sim::brain::starter::latest_form(&f.name);
    [&f.unlock1.name, &f.unlock2.name, &f.low.name].map(|mv| bf_core::roster::shown_move(&f.name, form, mv))
}

/// How long a fighter's move's own sound is written to last (`None`: the fighter has no sheet or no such move).
fn written_secs(fighter: &str, name: &str) -> Option<f64> {
    bf_content::composer2::idiom::sheet(fighter)?
        .reads
        .moves
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, s)| *s)
}

/// The starter fight of a pair as the app starts it: written parts where the theme has them, the rework's rules.
fn fight_file(left: &str, right: &str, dmg: f64) -> Result<FightFile, Fail> {
    let mut ff = bf_content::starter(left, right).map_err(|e| Fail(format!("{left} against {right}: {e}.")))?;
    let classic = ff.music.arrangement.clone();
    ff.music.arrangement = bf_content::themes::COMPOSED.to_string();
    if bf_content::validate(&ff).is_err() {
        ff.music.arrangement = classic;
    }
    ff.dmg_scale = dmg;
    ff.pair_rules.insert("rework".into(), Value::Int(REWORK));
    let form = |n: &str| Value::Int(bf_sim::brain::starter::latest_form(n));
    ff.pair_rules
        .insert("forms".into(), Value::List(vec![form(left), form(right)]));
    Ok(ff)
}

/// What the fights of one pairing gave.
#[derive(Default)]
struct Listened {
    /// Each use of a move by its fighter, at the level of the fighter's own sounds while it ran.
    heard: Heard,
    /// By fighter: the level of its own sounds away from its moves (its everyday effects).
    everyday: BTreeMap<String, Vec<f64>>,
}

/// The level of what differs between two mixes over the spans (in frames), every bus together.
fn differs(mix: &Mix, other: &Mix, spans: &[(usize, usize)]) -> f64 {
    let (mut sum, mut n) = (0.0, 0usize);
    for &(a, b) in spans {
        n += b.saturating_sub(a);
        for bus in mix.bus_names() {
            let (Some(x), y) = (mix.bus(bus), other.bus(bus)) else {
                continue;
            };
            for (i, f) in x.iter().enumerate().take(b).skip(a) {
                let o = y.and_then(|y| y.get(i)).copied().unwrap_or([0.0, 0.0]);
                sum += (f[0] - o[0]).powi(2) + (f[1] - o[1]).powi(2);
            }
        }
    }
    if n == 0 { 0.0 } else { (sum / (2 * n) as f64).sqrt() }
}

/// The fight's mix; with `silent`, that side's own part plays nothing (the written part and the band stay).
fn mix_of(rec: &Recording, ff: &FightFile, silent: Option<usize>) -> Result<Mix, String> {
    let built = catch_unwind(AssertUnwindSafe(|| -> Result<Mix, bf_content::ContentError> {
        let show = Show::new(rec, ff)?;
        let build = match silent {
            Some(k) => SoundBuild::with_stand_in(&show, rec, ff, k)?,
            None => SoundBuild::new(&show, rec, ff)?,
        };
        build.score()
    }));
    match built {
        Ok(mix) => mix.map_err(|e| e.to_string()),
        Err(_) => Err("its sound could not be made".to_string()),
    }
}

/// Fights one pairing and listens to its fights.
///
/// A fighter's own part is what plays its special moves' sounds (the composer writes the rest), so the fight's
/// mix is made twice more, each time with one fighter's own part silent: what differs is that fighter's own
/// sounds, and what differs while a move runs is the move's sound.
fn listen(
    left: &FighterCfg,
    right: &FighterCfg,
    a: &Args,
    ctx: &Ctx,
    already: Option<&BTreeSet<(String, String)>>,
) -> Result<Listened, Fail> {
    let names = [left.name.as_str(), right.name.as_str()];
    let mut out = Listened::default();
    // a later pass listens only to fights with a move no earlier fight used
    let mut fights = if already.is_some() { a.fights } else { 0 };
    // a pairing that never ends in a K.O. is fought with harder hits
    for harder in [1.0, 2.0, 4.0, 8.0] {
        let mut ff = fight_file(names[0], names[1], a.dmg * harder)?;
        let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).map_err(|e| Fail(format!("{e}.")))?;
        for seed in 1..=MOST_SEEDS {
            if ctx.cancel.load(Ordering::Relaxed) {
                return Ok(out);
            }
            let rec = bf_sim::run(&Setup { seed, ..base.clone() }, true).map_err(|e| Fail(format!("{e}.")))?;
            let Some(t_ko) = rec.t_ko else { continue };
            // each fighter's moves in this fight: (when, name)
            let mut uses: [Vec<(f64, String)>; 2] = [Vec::new(), Vec::new()];
            for e in rec.events.iter().filter(|e| e.kind == "ability" && e.t < t_ko) {
                if let (Some(Value::Int(who)), Some(Value::Str(mv))) = (e.fields.first(), e.fields.get(1))
                    && let Some(list) = usize::try_from(*who).ok().and_then(|k| uses.get_mut(k))
                {
                    list.push((e.t, mv.clone()));
                }
            }
            // past the fights asked for, only a fight with a move not heard yet is listened to
            let key = |k: usize, mv: &str| (names[k].to_string(), mv.to_string());
            let heard = |k: usize, mv: &str| {
                out.heard.contains_key(&key(k, mv)) || already.is_some_and(|set| set.contains(&key(k, mv)))
            };
            let news = [0, 1].map(|k| uses[k].iter().any(|(_, mv)| !heard(k, mv)));
            if fights >= a.fights && !news[0] && !news[1] {
                continue;
            }
            ff.seed = Some(seed);
            let fail = |e: String| Fail(format!("{} against {}, seed {seed}: {e}.", names[0], names[1]));
            let mix = mix_of(&rec, &ff, None).map_err(fail)?;
            let buses = bf_content::fighter_buses(&ff).map_err(|e| fail(e.to_string()))?;
            let t_fight = ff.grid().t_fight;
            let at = |t: f64| (t * SR as f64) as usize;
            for (k, name) in names.iter().enumerate() {
                if uses[k].is_empty() || (fights >= a.fights && !news[k]) {
                    continue;
                }
                let Some(bus) = mix.bus(&buses[k]) else {
                    continue;
                };
                let own = db(rms(&bus[at(t_fight).min(bus.len())..at(t_ko).min(bus.len())]));
                let without = mix_of(&rec, &ff, Some(k)).map_err(fail)?;
                let mut away = Vec::new();
                let mut busy: BTreeMap<String, f64> = BTreeMap::new();
                let mut from = t_fight;
                for (i, (t, mv)) in uses[k].iter().enumerate() {
                    if *t > from {
                        away.push((at(from), at(*t)));
                    }
                    from = from.max(t + LATER_SECS);
                    // a move used again while it is still being listened to is the same sound
                    if busy.get(mv).is_some_and(|until| t < until) {
                        continue;
                    }
                    // while its sound is written to last, else until the fighter's next other move (4 s at most)
                    let end = match written_secs(name, mv).filter(|s| *s > 0.0) {
                        Some(secs) => t + secs.clamp(SHORTEST, LONGEST),
                        None => {
                            let next = uses[k][i + 1..].iter().find(|(n, other)| n > t && other != mv);
                            next.map_or(f64::MAX, |(n, _)| *n).min(t + LATER_SECS)
                        }
                    }
                    .min(t_ko);
                    busy.insert(mv.clone(), end);
                    if end - t >= SHORTEST / 2.0 {
                        let level = db(differs(&mix, &without, &[(at(*t), at(end))])) - own;
                        out.heard.entry(key(k, mv)).or_default().push(level);
                    }
                }
                if t_ko > from {
                    away.push((at(from), at(t_ko)));
                }
                out.everyday
                    .entry((*name).to_string())
                    .or_default()
                    .push(db(differs(&mix, &without, &away)) - own);
            }
            fights += 1;
        }
        if fights >= a.fights {
            break;
        }
    }
    Ok(out)
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let roster = bf_content::roster();
    let offered = bf_content::offered(Game::Boxing);
    let find = |name: &str| roster.iter().find(|f| f.name == name);
    if a.fights == 0 || a.dmg.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return Err(Fail::new("--fights and --dmg must be above 0."));
    }
    let mut jobs: Vec<(&FighterCfg, &FighterCfg)> = Vec::new();
    let mut listed: Vec<&FighterCfg> = Vec::new();
    match &a.only {
        Some(name) => {
            let name = name.to_uppercase();
            let Some(i) = offered.iter().position(|n| *n == name) else {
                return Err(Fail(format!("{name:?} is not an offered fighter.")));
            };
            let (Some(l), Some(r)) = (find(offered[i]), find(offered[(i + 1) % offered.len()])) else {
                return Err(Fail::new("the roster does not hold the offered fighters."));
            };
            jobs.push((l, r));
            listed.push(l);
        }
        None => {
            for pair in offered.chunks(2) {
                let other = if pair.len() == 2 { pair[1] } else { offered[0] };
                let (Some(l), Some(r)) = (find(pair[0]), find(other)) else {
                    return Err(Fail::new("the roster does not hold the offered fighters."));
                };
                jobs.push((l, r));
            }
            listed.extend(offered.iter().filter_map(|n| find(n)));
        }
    }
    let all: Mutex<Listened> = Mutex::new(Listened::default());
    let failed: Mutex<Option<String>> = Mutex::new(None);
    let heard_so_far = |m: &Mutex<Listened>| -> BTreeSet<(String, String)> {
        let all = m.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        all.heard.keys().cloned().collect()
    };
    // the first pass fights the pairs; each later one gives a fighter with a move nobody has heard another opponent
    for (pass, step) in OPPONENTS.iter().enumerate() {
        let already = (pass > 0).then(|| heard_so_far(&all));
        if let Some(set) = &already {
            jobs.clear();
            for f in &listed {
                let unheard = moves(f)
                    .iter()
                    .any(|mv| !set.contains(&(f.name.clone(), (*mv).to_string())));
                let at = offered.iter().position(|n| *n == f.name).unwrap_or(0);
                if let (true, Some(other)) = (unheard, find(offered[(at + step) % offered.len()])) {
                    jobs.push((f, other));
                }
            }
        }
        let next = AtomicUsize::new(0);
        std::thread::scope(|s| {
            for _ in 0..ctx.workers.max(1) {
                s.spawn(|| {
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&(left, right)) = jobs.get(i) else { break };
                        if ctx.cancel.load(Ordering::Relaxed) {
                            break;
                        }
                        match listen(left, right, a, ctx, already.as_ref()) {
                            Ok(mut one) => {
                                let mut all = all.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                                for (key, mut levels) in std::mem::take(&mut one.heard) {
                                    all.heard.entry(key).or_default().append(&mut levels);
                                }
                                for (name, mut levels) in std::mem::take(&mut one.everyday) {
                                    all.everyday.entry(name).or_default().append(&mut levels);
                                }
                            }
                            Err(Fail(words)) => {
                                *failed.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(words);
                            }
                        }
                    }
                });
            }
        });
    }
    if let Some(words) = failed.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner) {
        return Err(Fail(words));
    }
    let all = all.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut rows = Vec::new();
    let mut text = vec![format!(
        "{:<20} {:<28} {:>5} {:>8} {:>9}  {:<9} {}",
        "fighter", "special move", "heard", "level dB", "everyday", "its sound", "verdict"
    )];
    let (mut quiet, mut unsure, mut unheard) = (Vec::new(), Vec::new(), Vec::new());
    for f in listed {
        let everyday = all.everyday.get(&f.name).map(|c| median(c));
        for mv in moves(f) {
            let levels = all
                .heard
                .get(&(f.name.clone(), mv.to_string()))
                .cloned()
                .unwrap_or_default();
            let level = median(&levels);
            let written = written_secs(&f.name, mv).filter(|s| *s > 0.0);
            let verdict = if levels.is_empty() {
                "not heard"
            } else if level < SILENT_DB {
                "silent"
            } else if level < FAINT_DB {
                "faint"
            } else if written.is_none() && everyday.is_some_and(|e| level < e + OVER_DB) {
                "cannot tell"
            } else {
                "ok"
            };
            match verdict {
                "silent" | "faint" => quiet.push(format!("{} {mv} ({verdict})", f.name)),
                "cannot tell" => unsure.push(format!("{} {mv}", f.name)),
                "not heard" => unheard.push(format!("{} {mv}", f.name)),
                _ => {}
            }
            let shown = |x: Option<f64>| {
                x.filter(|x| x.is_finite())
                    .map_or("-".to_string(), |x| format!("{x:.1}"))
            };
            text.push(format!(
                "{:<20} {:<28} {:>5} {:>8} {:>9}  {:<9} {verdict}",
                f.name,
                mv,
                levels.len(),
                shown((!levels.is_empty()).then_some(level)),
                shown(everyday),
                written.map_or("later".to_string(), |s| format!("{s:.2} s")),
            ));
            rows.push(json!({
                "fighter": f.name,
                "move": mv,
                "heard": levels.len(),
                "level_db": if levels.is_empty() { serde_json::Value::Null } else { num(level) },
                "everyday_db": everyday.map(num),
                "written_secs": written.map(num),
                "verdict": verdict,
            }));
        }
    }
    if ctx.json {
        say_json(&json!({ "moves": rows, "quiet": quiet, "cannot_tell": unsure, "not_heard": unheard }));
    } else {
        for (title, list) in [
            ("special moves make little or no sound", &quiet),
            (
                "could not be told from the fighter's everyday sounds (as loud as the move)",
                &unsure,
            ),
            ("were never used", &unheard),
        ] {
            text.push(String::new());
            text.push(format!("{} {title}:", list.len()));
            text.extend(list.iter().cloned());
        }
        say(&text.join("\n"));
    }
    Ok(())
}
