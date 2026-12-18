//! `ballfight check <fight.toml> [--seed N | --rec F]`: every check a video must pass before it is rendered
//! (focus, safe zone, levels, band, loudness, flashes, the loop's picture and sound), on the soundtrack and the
//! frames the render would make. Exit code 1 when one fails.
//!
//! A Bar Fight file is checked as a Bar Fight (`bf_export::checks::bar::pre_render`): the match of its seed, its
//! soundtrack and its page, with the checks of a boxing video but the focus (the page has no lens), then the beat
//! grid and the K.O. window; its `--json` also names the game. As for boxing, the soundtrack is checked as it is
//! built, before the fixes the render makes. `--rec`, which reads a boxing recording, is refused for a Bar Fight.
//!
//! A Stage Dive file is played from its seed and gets the checks its render runs (`bf_export::dive_pre_render`:
//! safe zone, levels, loudness, the pushes on the beat grid, the K.O. in its window, the loop's picture and sound).

use std::path::PathBuf;
use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_export::{BandPlan, CheckResult, dive_pre_render, pre_render};
use bf_story::{BeatSheet, story};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{Ctx, Done, Fail, load_fight, need_ko, note, num, read_fight, say, say_json, seed_of, the_fight};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N", conflicts_with = "rec")]
    seed: Option<u64>,
    /// Read this recording instead of fighting the seed.
    #[arg(long, value_name = "FILE")]
    rec: Option<PathBuf>,
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    if read_fight(&a.fight)?.0.game == Game::StageDive {
        return run_dive(a, ctx);
    }
    let ff = load_fight(&a.fight)?;
    if ff.game == Game::BarFight {
        return bar_fight(a, ctx, &ff);
    }
    let rec = the_fight(&ff, &a.fight, a.rec.as_deref(), a.seed, true)?;
    need_ko(&rec)?;
    let content = |e: bf_content::ContentError| Fail(format!("{}: {e}.", a.fight.display()));
    note("check: building the soundtrack");
    let st = bf_content::build_soundtrack(&rec, &ff).map_err(content)?;
    let rec = Arc::new(rec);
    let pic = bf_content::build_picture(Arc::clone(&rec), &ff).map_err(content)?;
    let cfg = &pic.ctx().cfg;
    let show = &pic.ctx().show;
    let sheet = BeatSheet::for_fight([&cfg[0], &cfg[1]], ff.bold()).shown_hp(ff.hp_shown());
    let lows = [rec.move_shown(0, &cfg[0].low.name), rec.move_shown(1, &cfg[1].low.name)];
    let st_story = story(&rec, &show.grid, &sheet, lows);
    let plan = BandPlan::of(&ff).map_err(content)?;
    note(&format!("check: drawing and measuring on {} threads", ctx.workers));
    let results = pre_render(&pic, &st, show, &st_story, &plan, ctx.workers, ctx.cancel)
        .ok_or_else(|| Fail::new("the checks were stopped (Ctrl+C)."))?;
    told(ctx, rec.seed, &results, None)
}

/// A Stage Dive file's checks: the match of the seed, checked as its render checks it.
fn run_dive(a: &Args, ctx: &Ctx) -> Done {
    let (ff, _) = read_fight(&a.fight)?;
    dive::no_recording(&a.fight, a.rec.as_deref())?;
    dive::checked(&ff, &a.fight)?;
    let seed = seed_of(&ff, &a.fight, a.seed)?;
    let m = dive::play(&ff, &a.fight, seed, true)?;
    if m.t_ko.is_none() {
        return Err(Fail(format!(
            "seed {seed} has no K.O. before the turns run out, so it has no video; choose another seed (ballfight \
             search lists seeds that fit)."
        )));
    }
    note(&format!(
        "check: building the soundtrack, then drawing and measuring on {} threads",
        ctx.workers
    ));
    let results = dive_pre_render(&ff, &Arc::new(m), ctx.workers, ctx.cancel).map_err(|e| match e {
        bf_export::ExportError::Cancelled(_) => Fail::new("the checks were stopped (Ctrl+C)."),
        e => Fail(format!("{}: {e}", a.fight.display())),
    })?;
    told(ctx, seed, &results, None)
}

/// `ballfight check` of a Bar Fight file: the checks of a Bar Fight video on the match of its seed (`--seed`, else
/// the file's), its soundtrack and its page.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    if a.rec.is_some() {
        return Err(crate::bar_rec_refused(&a.fight));
    }
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = crate::bar_match(ff, &a.fight, seed, true)?;
    crate::bar_need_ko(&m)?;
    let content = |e: bf_content::ContentError| Fail(format!("{}: {e}.", a.fight.display()));
    note("check: building the Bar Fight soundtrack");
    let st = bf_content::build_bar_soundtrack(&m, ff).map_err(content)?;
    let show = bf_content::BarSound::of(&m).map_err(content)?.show;
    let pic = bf_content::build_bar_picture(Arc::new(m), ff).map_err(content)?;
    let plan = BandPlan::of_bar(ff).map_err(content)?;
    note(&format!("check: drawing and measuring on {} threads", ctx.workers));
    let results = bf_export::checks::bar::pre_render(&pic, &st, &show, &plan, ctx.workers, ctx.cancel)
        .ok_or_else(|| Fail::new("the checks were stopped (Ctrl+C)."))?;
    told(ctx, seed, &results, Some(Game::BarFight))
}

/// Says the checks' results, a line each (or as JSON: the seed, whether every check passed, every check, and the game
/// for a Bar Fight), and fails with the first that did not pass.
fn told(ctx: &Ctx, seed: u64, results: &[CheckResult], game: Option<Game>) -> Done {
    let failed = results.iter().find(|r| !r.pass).cloned();
    if ctx.json {
        let mut v = json!({
            "seed": seed,
            "pass": failed.is_none(),
            "checks": results.iter().map(check_json).collect::<Vec<_>>(),
        });
        if let Some(game) = game {
            v["game"] = json!(game.word());
        }
        say_json(&v);
    } else {
        for r in results {
            say(&check_line(r));
        }
    }
    match failed {
        Some(r) => Err(Fail(format!("the {} check failed: {}", r.name, r.summary))),
        None => Ok(()),
    }
}

/// A check's result as JSON.
pub fn check_json(r: &CheckResult) -> Value {
    let numbers: serde_json::Map<String, Value> = r.numbers.iter().map(|(k, v)| (k.clone(), num(*v))).collect();
    json!({"name": r.name, "pass": r.pass, "summary": r.summary, "numbers": numbers})
}

/// A check's result as a line of text.
pub fn check_line(r: &CheckResult) -> String {
    format!("{} {}: {}", if r.pass { "pass" } else { "FAIL" }, r.name, r.summary)
}
