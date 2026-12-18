//! `ballfight hash <fight.toml> --seeds 1,2,3`: one line per seed, `left right seed winner t_ko n_events hash`, as
//! `studio/replay/hashes.txt` writes them (the winner as the fighter's index, `-` for none; the hash is the
//! recording's content hash over every event and every per-frame value). Two PCs or two builds that give the same
//! lines fight the same fights.
//!
//! A Bar Fight's line is `left right seed winner t_ko n_turns hash`: the winner as its side's index (A 0, B 1), the
//! time of the hit that popped the last ball, and the hash of the match's JSON, the whole record `sim --out` writes
//! (the first 16 hex digits of its SHA-256).
//!
//! A Stage Dive file gives `left right seed winner t_ko n_turns hash` for each seed, the winner as the side's number
//! and the hash over the match's JSON (as `sim --out` writes it).

use std::path::PathBuf;

use bf_barfight::Side;
use bf_core::fightfile::{FightFile, Game};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{Ctx, Done, load_game, match_hash, match_json, num, say, say_json, stopped};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file (its own seed is not used).
    fight: PathBuf,
    /// The seeds, separated by commas: 1,2,3.
    #[arg(long, value_name = "LIST", value_parser = seed_list)]
    seeds: Seeds,
}

#[derive(Clone)]
pub struct Seeds(Vec<u64>);

fn seed_list(text: &str) -> Result<Seeds, String> {
    let seeds = text
        .split(',')
        .map(|s| s.trim().parse::<u64>())
        .collect::<Result<Vec<u64>, _>>()
        .map_err(|_| "give whole numbers from 0 up, separated by commas, such as 1,2,3".to_string())?;
    Ok(Seeds(seeds))
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let ff = load_game(&a.fight)?;
    match ff.game {
        Game::Boxing => boxing(a, ctx, &ff),
        Game::BarFight => bar_fight(a, ctx, &ff),
        Game::StageDive => stage_dive(a, ctx, &ff),
    }
}

/// The text of a value, or `-` for none.
fn or_dash(x: Option<String>) -> String {
    x.unwrap_or_else(|| "-".to_string())
}

/// The replay lines of boxing's fights.
fn boxing(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let mut fights: Vec<Value> = Vec::new();
    for &seed in &a.seeds.0 {
        stopped(ctx, "the hashing")?;
        let rec = crate::fight(ff, &a.fight, seed, true)?;
        if ctx.json {
            fights.push(json!({
                "seed": seed,
                "winner": rec.winner,
                "t_ko": rec.t_ko.map(num),
                "events": rec.events.len(),
                "hash": rec.hash(),
            }));
        } else {
            say(&format!(
                "{} {} {seed} {} {} {} {}",
                ff.fighters[0],
                ff.fighters[1],
                or_dash(rec.winner.map(|w| w.to_string())),
                or_dash(rec.t_ko.map(|t| t.to_string())),
                rec.events.len(),
                rec.hash()
            ));
        }
    }
    if ctx.json {
        say_json(&json!({"fighters": ff.fighters, "fights": fights}));
    }
    Ok(())
}

/// The replay lines of a Bar Fight's matches.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let mut fights: Vec<Value> = Vec::new();
    for &seed in &a.seeds.0 {
        stopped(ctx, "the hashing")?;
        let m = crate::bar_match(ff, &a.fight, seed, true)?;
        let hash = match_hash(&match_json(&m)?);
        let winner = m.winner.map(Side::index);
        if ctx.json {
            fights.push(json!({
                "seed": seed,
                "winner": winner,
                "ko_turn": m.ko_turn,
                "t_ko": m.t_ko.map(num),
                "turns": m.turns.len(),
                "hash": hash,
            }));
        } else {
            say(&format!(
                "{} {} {seed} {} {} {} {hash}",
                ff.fighters[0],
                ff.fighters[1],
                or_dash(winner.map(|w| w.to_string())),
                or_dash(m.t_ko.map(|t| t.to_string())),
                m.turns.len()
            ));
        }
    }
    if ctx.json {
        say_json(&json!({"game": Game::BarFight.word(), "fighters": ff.fighters, "fights": fights}));
    }
    Ok(())
}

/// A Stage Dive file's replay lines: each seed's match, recorded, hashed over its JSON.
fn stage_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let mut fights: Vec<Value> = Vec::new();
    for &seed in &a.seeds.0 {
        stopped(ctx, "the hashing")?;
        let m = dive::play(ff, &a.fight, seed, true)?;
        let hash = dive::match_hash(&m)?;
        if ctx.json {
            fights.push(json!({
                "seed": seed,
                "winner": m.winner,
                "t_ko": m.t_ko.map(num),
                "turns": m.turns.len(),
                "hash": hash,
            }));
        } else {
            say(&format!(
                "{} {} {seed} {} {} {} {hash}",
                ff.fighters[0],
                ff.fighters[1],
                or_dash(m.winner.map(|w| w.to_string())),
                or_dash(m.t_ko.map(|t| t.to_string())),
                m.turns.len(),
            ));
        }
    }
    if ctx.json {
        say_json(&json!({
            "game": Game::StageDive.word(),
            "fighters": ff.fighters,
            "sides": ff.dive.sides,
            "fights": fights
        }));
    }
    Ok(())
}
