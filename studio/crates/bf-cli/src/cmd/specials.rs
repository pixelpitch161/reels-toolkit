//! `ballfight specials [--only NAME] [--fights N] [--dmg X]`: listen to every fighter's special moves and list the
//! ones that make no sound (a dev tool of the fight rework,
//! `docs/studio/2026-12-08-fight-rework-ground-rules-design.md`: every special move plays noise or notes).
//!
//! The offered fighters are fought two by two, as a fight started in the app is (the starter fight of the pair,
//! the written-parts arrangement, the rework's ground rules), and the soundtrack of each fight is built. Under
//! written parts a fighter's own part keeps clear of its special moves, so what its bus holds while a move runs is
//! the move's own sound (and the tail of the note before it). For every time a move is used the tool measures the
//! fighter's bus from the move's start for as long as the move's sound is written to last (at least 0.4 s), and
//! prints, per move: how often it was heard, the median level against the fighter's own level over the fight, and
//! a verdict: `silent` (under -30 dB against its own level: nothing but a tail), `faint` (under -15 dB), else
//! `ok`. A move whose sound is written as 0 seconds long is marked `no sound written`; one no fight used is
//! `not heard`.

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_content::composer2::fight_map::MOVE_SECS;
use bf_core::event::Value;
use bf_core::fightfile::FightFile;
use bf_core::roster::FighterCfg;
use bf_sim::Setup;
use bf_sound::SR;
use serde_json::json;

use crate::{Ctx, Done, Fail, num, say, say_json};

/// A move's sound is listened to for at least this long, and at most [`LONGEST`], in seconds.
const SHORTEST: f64 = 0.4;
const LONGEST: f64 = 2.5;
/// Under this against the fighter's own level, a move is silent; under [`FAINT_DB`], faint.
const SILENT_DB: f64 = -30.0;
const FAINT_DB: f64 = -15.0;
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
    ff.pair_rules.insert("rework".into(), Value::Int(1));
    let form = |n: &str| Value::Int(bf_sim::brain::starter::latest_form(n));
    ff.pair_rules
        .insert("forms".into(), Value::List(vec![form(left), form(right)]));
    Ok(ff)
}

/// Fights one pairing and listens to its fights: each use of a move by its fighter, at its level.
fn listen(left: &FighterCfg, right: &FighterCfg, a: &Args, ctx: &Ctx) -> Result<Heard, Fail> {
    let names = [left.name.as_str(), right.name.as_str()];
    let mut ff = fight_file(names[0], names[1], a.dmg)?;
    let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).map_err(|e| Fail(format!("{e}.")))?;
    let mut heard = Heard::new();
    let mut fights = 0;
    for seed in 1..=MOST_SEEDS {
        if ctx.cancel.load(Ordering::Relaxed) {
            break;
        }
        let rec = bf_sim::run(&Setup { seed, ..base.clone() }, true).map_err(|e| Fail(format!("{e}.")))?;
        let Some(t_ko) = rec.t_ko else { continue };
        // past the fights asked for, only a fight with a move not heard yet is listened to
        let news = rec
            .events
            .iter()
            .filter(|e| e.kind == "ability" && e.t < t_ko)
            .any(|e| match (e.fields.first(), e.fields.get(1)) {
                (Some(Value::Int(who)), Some(Value::Str(mv))) => usize::try_from(*who)
                    .ok()
                    .and_then(|k| names.get(k))
                    .is_some_and(|n| !heard.contains_key(&((*n).to_string(), mv.clone()))),
                _ => false,
            });
        if fights >= a.fights && !news {
            continue;
        }
        ff.seed = Some(seed);
        let st = bf_content::build_soundtrack(&rec, &ff)
            .map_err(|e| Fail(format!("{} against {}, seed {seed}: {e}.", names[0], names[1])))?;
        fights += 1;
        let at = |t: f64, n: usize| ((t * SR as f64) as usize).min(n);
        let t_fight = ff.grid().t_fight;
        for (k, name) in names.iter().enumerate() {
            let Some(bus) = st.stems.get(&name.to_lowercase()) else {
                continue;
            };
            let own = rms(&bus[at(t_fight, bus.len())..at(t_ko, bus.len())]);
            for e in rec.events.iter().filter(|e| e.kind == "ability" && e.t < t_ko) {
                let (Some(Value::Int(who)), Some(Value::Str(mv))) = (e.fields.first(), e.fields.get(1)) else {
                    continue;
                };
                if *who != k as i64 {
                    continue;
                }
                let secs = written_secs(name, mv).unwrap_or(MOVE_SECS).clamp(SHORTEST, LONGEST);
                let level = rms(&bus[at(e.t, bus.len())..at((e.t + secs).min(t_ko), bus.len())]);
                heard
                    .entry(((*name).to_string(), mv.clone()))
                    .or_default()
                    .push(db(level) - db(own));
            }
        }
    }
    Ok(heard)
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let roster = bf_content::roster();
    let offered = bf_content::available();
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
    let next = AtomicUsize::new(0);
    let all: Mutex<Heard> = Mutex::new(Heard::new());
    let failed: Mutex<Option<String>> = Mutex::new(None);
    std::thread::scope(|s| {
        for _ in 0..ctx.workers.max(1) {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(&(left, right)) = jobs.get(i) else { break };
                    if ctx.cancel.load(Ordering::Relaxed) {
                        break;
                    }
                    match listen(left, right, a, ctx) {
                        Ok(heard) => {
                            let mut all = all.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                            for (key, mut levels) in heard {
                                all.entry(key).or_default().append(&mut levels);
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
    if let Some(words) = failed.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner) {
        return Err(Fail(words));
    }
    let all = all.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut rows = Vec::new();
    let mut text = vec![format!(
        "{:<16} {:<22} {:>5} {:>8} {:>8}  {}",
        "fighter", "special move", "heard", "level dB", "written", "verdict"
    )];
    let mut quiet = Vec::new();
    for f in listed {
        for mv in [&f.unlock1.name, &f.unlock2.name, &f.low.name] {
            let levels = all.get(&(f.name.clone(), mv.clone())).cloned().unwrap_or_default();
            let level = median(&levels);
            let written = written_secs(&f.name, mv);
            let verdict = if levels.is_empty() {
                "not heard"
            } else if level < SILENT_DB {
                "silent"
            } else if written == Some(0.0) {
                "no sound written"
            } else if level < FAINT_DB {
                "faint"
            } else {
                "ok"
            };
            if matches!(verdict, "silent" | "no sound written" | "faint") {
                quiet.push(format!("{} {mv} ({verdict})", f.name));
            }
            text.push(format!(
                "{:<16} {:<22} {:>5} {:>8} {:>8}  {verdict}",
                f.name,
                mv,
                levels.len(),
                if levels.is_empty() {
                    "-".to_string()
                } else {
                    format!("{level:.1}")
                },
                written.map_or("-".to_string(), |s| format!("{s:.2} s")),
            ));
            rows.push(json!({
                "fighter": f.name,
                "move": mv,
                "heard": levels.len(),
                "level_db": if levels.is_empty() { serde_json::Value::Null } else { num(level) },
                "written_secs": written.map(num),
                "verdict": verdict,
            }));
        }
    }
    if ctx.json {
        say_json(&json!({ "moves": rows, "quiet": quiet }));
    } else {
        text.push(String::new());
        text.push(format!("{} special moves make little or no sound:", quiet.len()));
        text.extend(quiet);
        say(&text.join("\n"));
    }
    Ok(())
}
