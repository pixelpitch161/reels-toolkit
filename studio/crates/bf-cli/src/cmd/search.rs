//! `ballfight search <fight.toml> [--from 1] [--stop 200] [--max N] [--out shortlist.json]`: fight the seeds from
//! `--from` upward until `--stop` of them fit the series (or `--max` seeds are checked), and list the best.
//!
//! The list is the Studio's shortlist: every fit, then the best 200 of the others, each group by story score
//! downward, then by seed. `--out` saves it as JSON (the same value `--json` prints).
//!
//! A Bar Fight (`game = "bar_fight"`) searches its matches against Bar Fight's beat sheet (`bf_story::fight_bar`);
//! its JSON names the game, and each candidate is a Bar Fight story (`story --json`'s).
//!
//! A Stage Dive file searches its matches, judged by what Find fights asks of them (`bf_story::stage_dive`); the winner
//! is a side, by letter. Its JSON names the game too.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use bf_core::fightfile::{FightFile, Game};
use bf_sim::Setup;
use bf_story::{
    BarSheet, BeatSheet, SearchEnd, SearchOpts, SearchProgress, SearchResult, fight_bar, search, search_by, stage_dive,
};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::cmd::story::{bar_story_json, story_json};
use crate::{Ctx, Done, Fail, fighters, json_text, load_game, new_file, note, say, say_json, secs, write_new};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file (its own seed is not used).
    fight: PathBuf,
    /// The first seed.
    #[arg(long, value_name = "N", default_value_t = 1)]
    from: u64,
    /// Stop when this many seeds fit.
    #[arg(long, value_name = "N", default_value_t = 200)]
    stop: usize,
    /// Check at most this many seeds (default: no limit; Ctrl+C stops the search and shows what it found).
    #[arg(long, value_name = "N")]
    max: Option<u64>,
    /// Save the shortlist as JSON in this new file.
    #[arg(long, value_name = "FILE")]
    out: Option<PathBuf>,
}

/// How many candidates the text output lists.
const SHOWN: usize = 10;

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let ff = load_game(&a.fight)?;
    if let Some(out) = &a.out {
        new_file(out)?;
    }
    let opts = SearchOpts {
        from: a.from,
        stop_fits: a.stop,
        max_seeds: a.max,
        workers: ctx.workers,
    };
    let last_note = Mutex::new(Instant::now());
    let progress = |p: SearchProgress| {
        let mut last = last_note.lock().unwrap_or_else(|e| e.into_inner());
        if last.elapsed() >= Duration::from_secs(1) {
            *last = Instant::now();
            note(&format!("search: {} seeds checked, {} fit", p.checked, p.fits));
        }
    };
    let t0 = Instant::now();
    let names = &ff.fighters;
    // the game's search, and its candidates as JSON
    let (found, list): (SearchResult, Vec<Value>) = match ff.game {
        Game::Boxing => {
            let cfg = fighters(&ff)?;
            let sheet = BeatSheet::for_fight(cfg, ff.bold()).shown_hp(ff.hp_shown());
            let base = bf_sim::setup_from(&ff, bf_content::roster(), 0)
                .map_err(|e| Fail(format!("{}: {e}.", a.fight.display())))?;
            let setup_for = |seed: u64| Setup { seed, ..base.clone() };
            let found = search(&setup_for, &sheet, &opts, &progress, ctx.cancel);
            let list = found
                .candidates
                .iter()
                .map(|c| story_json(&c.story, &c.verdict, names))
                .collect();
            (found, list)
        }
        Game::BarFight => {
            let base = crate::bar_setup(&ff, &a.fight, 0)?;
            let sheet = BarSheet::new();
            let fight = |seed: u64| fight_bar(&bf_barfight::Setup { seed, ..base.clone() }, &sheet);
            let found = search_by(&fight, &opts, &progress, ctx.cancel);
            let list = found
                .candidates
                .iter()
                .map(|c| bar_story_json(&c.story, &c.verdict, names, &sheet))
                .collect();
            (found, list)
        }
        Game::StageDive => {
            let found = search_dive(&ff, a, &opts, &progress, ctx)?;
            let list = found
                .candidates
                .iter()
                .map(|c| dive::story_json(c, None, &ff))
                .collect();
            (found, list)
        }
    };
    let fits = found.candidates.iter().filter(|c| c.verdict.fits).count();
    let end = match &found.end {
        SearchEnd::Failed(why) => return Err(Fail(format!("{}: {why}.", a.fight.display()))),
        SearchEnd::Full => "full",
        SearchEnd::OutOfSeeds => "out_of_seeds",
        SearchEnd::Stopped => "stopped",
    };
    note(&format!(
        "search: {} seeds checked from seed {} in {:.1} s, {fits} fit",
        found.checked,
        a.from,
        t0.elapsed().as_secs_f64()
    ));
    let mut value = json!({
        "fight": a.fight.display().to_string(),
        "from": a.from,
        "checked": found.checked,
        "end": end,
        "fits": fits,
        "best": list.first().cloned().unwrap_or(Value::Null),
        "candidates": list,
    });
    // boxing's shortlist as it always was; any other game's names it
    if ff.game != Game::Boxing {
        value["game"] = json!(ff.game.word());
    }
    if let Some(out) = &a.out {
        write_new(out, format!("{}\n", json_text(&value)).as_bytes())?;
    }
    if ctx.json {
        say_json(&value);
    } else {
        // a Bar Fight's K.O. is a turn as well as a time
        let bar = ff.game == Game::BarFight;
        let turn = if bar { "turn  " } else { "" };
        say(&format!(
            "seed       fits  score  winner     K.O.      {turn}lead changes"
        ));
        for c in found.candidates.iter().take(SHOWN) {
            let st = &c.story;
            let winner = match st.winner {
                Some(w) if ff.game == Game::StageDive => dive::letter(w).to_string(),
                w => w.and_then(|w| names.get(w)).map_or("-", String::as_str).to_string(),
            };
            let ko = st.turns.iter().position(|t| t.ko);
            let turn = match ko {
                Some(i) if bar => format!("{:<5} ", i + 1),
                _ if bar => "-     ".to_string(),
                _ => String::new(),
            };
            say(&format!(
                "{:<10} {:<5} {:<6.2} {:<10} {:<9} {turn}{}",
                c.seed,
                if c.verdict.fits { "yes" } else { "no" },
                c.verdict.score,
                winner,
                st.t_ko.map_or("-".to_string(), secs),
                st.lead_changes
            ));
        }
        match found.candidates.first() {
            Some(best) if best.verdict.fits => say(&format!(
                "best: seed {} (fits, story score {:.2})",
                best.seed, best.verdict.score
            )),
            _ => say("best: none of the seeds checked fits the series"),
        }
        if let Some(out) = &a.out {
            say(&format!("saved {}", out.display()));
        }
    }
    if ctx.cancel.load(Ordering::SeqCst) || found.end == SearchEnd::Stopped {
        return Err(Fail(format!(
            "the search was stopped (Ctrl+C) after {} seeds; what it found is shown above.",
            found.checked
        )));
    }
    Ok(())
}

/// Stage Dive's search: the matches of the seeds under the fight file, judged as the desk's Find fights judges them.
fn search_dive(
    ff: &FightFile,
    a: &Args,
    opts: &SearchOpts,
    progress: &(dyn Fn(SearchProgress) + Sync),
    ctx: &Ctx,
) -> Result<SearchResult, Fail> {
    let base = dive::setup(ff, &a.fight, 0)?;
    let sheet = stage_dive::Sheet::new();
    if ff.dive.pace == 0.0 {
        note("search: the file's Pace and Home are not set, so few of its fights may fit; balance --write sets them");
    }
    Ok(search_by(
        &|seed| stage_dive::candidate(&base.with_seed(seed), &sheet),
        opts,
        progress,
        ctx.cancel,
    ))
}
