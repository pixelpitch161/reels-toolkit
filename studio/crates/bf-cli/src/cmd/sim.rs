//! `ballfight sim <fight.toml> [--seed N] --out <file.bfrec>`: fight one seed and save its recording.
//!
//! A Stage Dive file (`game = "stage_dive"`) plays the seed's match instead, prints one line a turn ("t13 A1 FLUTE
//! walks 2, shoves B2 EUPHONIUM off the front") and the outcome, and `--out` writes the match as JSON.

use std::path::{Path, PathBuf};

use bf_core::fightfile::{FightFile, Game};
use serde_json::json;

use crate::cmd::dive;
use crate::{
    Ctx, Done, content_checked, json_text, new_file, read_fight, say, say_json, secs, seed_of, stopped, write_new,
    write_new_with,
};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
    /// The recording to write (a new file); a Stage Dive's match as JSON.
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let (ff, _) = read_fight(&a.fight)?;
    if ff.game == Game::StageDive {
        return run_dive(a, ctx, &ff);
    }
    content_checked(&ff, &a.fight)?;
    let seed = seed_of(&ff, &a.fight, a.seed)?;
    new_file(&a.out)?;
    let rec = crate::fight(&ff, &a.fight, seed, true)?;
    stopped(ctx, "the fight")?;
    write_new_with(&a.out, |tmp: &Path| rec.write(tmp).map_err(|e| e.to_string()))?;
    let winner = rec.winner.and_then(|w| rec.names.get(w)).cloned();
    if ctx.json {
        say_json(&json!({
            "seed": seed,
            "winner": rec.winner,
            "winner_name": winner,
            "t_ko": rec.t_ko,
            "events": rec.events.len(),
            "frames": rec.frames(),
            "hash": rec.hash(),
            "out": a.out.display().to_string(),
        }));
    } else {
        let outcome = match (&winner, rec.t_ko) {
            (Some(w), Some(t)) => format!("{w} wins by K.O. at {}", secs(t)),
            _ => "no K.O.".to_string(),
        };
        say(&format!(
            "seed {seed}: {outcome}, {} events, hash {}; saved {}",
            rec.events.len(),
            rec.hash(),
            a.out.display()
        ));
    }
    Ok(())
}

/// A Stage Dive file's match of the seed: a line a turn, the outcome, and the match as JSON in `--out`.
fn run_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    dive::checked(ff, &a.fight)?;
    let seed = seed_of(ff, &a.fight, a.seed)?;
    new_file(&a.out)?;
    let m = dive::play(ff, &a.fight, seed, true)?;
    stopped(ctx, "the match")?;
    let value = dive::match_json(&m)?;
    write_new(&a.out, format!("{}\n", json_text(&value)).as_bytes())?;
    let sides = &ff.dive.sides;
    if ctx.json {
        say_json(&json!({
            "seed": seed,
            "kind": m.kind.word(),
            "winner": m.winner,
            "winner_side": m.winner.map(|w| dive::letter(usize::from(w)).to_string()),
            "t_ko": m.t_ko,
            "turns": m.turns.len(),
            "hash": dive::match_hash(&m)?,
            "out": a.out.display().to_string(),
        }));
    } else {
        for t in &m.turns {
            say(&dive::turn_line(&m, t));
        }
        let outcome = match (m.winner, m.t_ko) {
            (Some(w), Some(t)) => format!(
                "{} wins by K.O. at {}",
                dive::side_named(sides, usize::from(w)),
                secs(t)
            ),
            _ => "no K.O.".to_string(),
        };
        say(&format!(
            "seed {seed}: {outcome} after {} turns; saved {}",
            m.turns.len(),
            a.out.display()
        ));
    }
    Ok(())
}
