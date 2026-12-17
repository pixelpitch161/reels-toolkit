//! `ballfight balance <fight.toml> [--write]`: find the damage handicap that makes the pairing even (the left
//! fighter wins 40 to 60 % of the decided fights, median K.O. 49 to 52 s), on the balance seeds from `1 << 40`.
//!
//! Fights are never edited to make them even: only the handicap changes. `--write` stores it in the fight file and
//! changes nothing else there: the `handicap = [..]` value is replaced in the file's own text, so comments, the
//! order of the keys and every other line stay as they were. The new text is read back and must be the same fight
//! file with the new handicap before it is written (through a temporary file beside it, then a rename). A file
//! whose handicap is not written on one line of its own (or not at all) is refused before the balance runs: the
//! rest of the file is never rewritten.
//!
//! A Stage Dive has no handicap (design 8.4): `balance` plays 400 test matches of the file as set and prints each
//! side's share of the wins, fair at 40 to 60 percent (a Free For All within 7 points of an even share). A squad side
//! under 40 percent gets one more fighter, or the other side one fewer when it is at four (BL2), on the stage for the
//! new head count (a start by the dice rolled again from the file's seed when the stage changes size, ruling 8), and a
//! second test says Fair or Can't make. `--write` is boxing's alone.

use std::path::{Path, PathBuf};
use std::time::Instant;

use bf_core::fightfile::{FightFile, Game};
use bf_sim::Setup;
use bf_stagedive::lineup::Kind;
use bf_stagedive::play::Setup as DiveSetup;
use bf_story::balance::BALANCE_SEED0;
use bf_story::{BalanceProgress, BalanceRound, Halt, Shares, Stats, auto_balance, balance_squads_from, dive_shares};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{
    Ctx, Done, Fail, content_checked, fighters, note, num, read_fight, say, say_json, temp_beside, write_whole,
};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// Store the handicap found in the fight file.
    #[arg(long)]
    write: bool,
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let (ff, text) = read_fight(&a.fight)?;
    if ff.game == Game::StageDive {
        return run_dive(a, ctx, &ff);
    }
    content_checked(&ff, &a.fight)?;
    if a.write && set_handicap(&text, [1.0, 1.0]).is_none() {
        return Err(one_line_handicap(&a.fight));
    }
    let cfg = fighters(&ff)?;
    let sheet = bf_story::BeatSheet::for_fight(cfg, ff.bold()).shown_hp(ff.hp_shown());
    let base =
        bf_sim::setup_from(&ff, bf_content::roster(), 0).map_err(|e| Fail(format!("{}: {e}.", a.fight.display())))?;
    let setup_for = |h: [f64; 2], seed: u64| {
        let mut s = Setup { seed, ..base.clone() };
        s.rules.dmg_side = Some(h);
        s
    };
    let start = [ff.handicap[0], ff.handicap[1]];
    let progress = |p: BalanceProgress| note(&format!("balance: step {} of {}", p.done, p.total));
    let t0 = Instant::now();
    let found = auto_balance(&setup_for, &sheet, start, ctx.workers, &progress, ctx.cancel).map_err(|h| match h {
        Halt::Cancelled => Fail::new("the balance was stopped (Ctrl+C), so nothing was written."),
        Halt::Failed(why) => Fail(format!("{}: {why}.", a.fight.display())),
    })?;
    note(&format!("balance: done in {:.1} s", t0.elapsed().as_secs_f64()));
    let h = found.handicap;
    let names = &ff.fighters;
    if ctx.json {
        let steps: Vec<Value> = found
            .steps
            .iter()
            .map(|s| {
                json!({
                    "round": s.round,
                    "what": match s.what { BalanceRound::Ratio => "ratio", BalanceRound::Scale => "scale" },
                    "handicap": [num(s.handicap[0]), num(s.handicap[1])],
                    "stats": stats_json(&s.stats),
                })
            })
            .collect();
        say_json(&json!({
            "fight": a.fight.display().to_string(),
            "was": [num(start[0]), num(start[1])],
            "handicap": [num(h[0]), num(h[1])],
            "in_band": found.in_band,
            "confirm": stats_json(&found.confirm),
            "steps": steps,
            "written": a.write,
        }));
    } else {
        let c = &found.confirm;
        say(&format!(
            "handicap: [{:?}, {:?}] (was [{:?}, {:?}])",
            h[0], h[1], start[0], start[1]
        ));
        say(&format!(
            "{} wins {:.1} % of {} decided fights of {}, median K.O. {:.2} s, no K.O. {:.1} %",
            names[0],
            100.0 * c.win_share,
            c.decided,
            c.n,
            c.ko_median,
            100.0 * c.no_ko_share
        ));
        say(&format!(
            "even (40 to 60 % wins, median K.O. 49 to 52 s): {}",
            if found.in_band { "yes" } else { "no" }
        ));
    }
    if a.write {
        write_handicap(&a.fight, &text, &ff, h)?;
        if !ctx.json {
            say(&format!("saved the handicap in {}", a.fight.display()));
        }
    }
    Ok(())
}

/// How many test matches a Stage Dive balance plays, each test (design 8.4).
const DIVE_TESTS: u64 = 400;

/// A Stage Dive file's balance: the win shares of the match as set and, for an unfair squad, BL2's one step and its
/// second test.
fn run_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let path = a.fight.display();
    if a.write {
        return Err(Fail(format!(
            "{path} is a Stage Dive, which has no handicap to write; balance prints its shares and what Balance would \
             change, and the desk makes the change."
        )));
    }
    dive::checked(ff, &a.fight)?;
    let setup = dive::setup(ff, &a.fight, 0)?;
    let seeds = BALANCE_SEED0..BALANCE_SEED0 + DIVE_TESTS;
    let test = |s: &DiveSetup| {
        dive_shares(s, seeds.clone(), ctx.workers, ctx.cancel).map_err(|h| match h {
            Halt::Cancelled => Fail::new("the balance was stopped (Ctrl+C)."),
            Halt::Failed(why) => Fail(format!("{path}: {why}.")),
        })
    };
    let t0 = Instant::now();
    note(&format!("balance: {DIVE_TESTS} test matches"));
    let first = test(&setup)?;
    let step = if first.fair {
        None
    } else {
        // a start by the dice rolls again, from the file's seed (0 before one is picked), when the stage changes size
        balance_squads_from(&setup, &first, &ff.dive.start, ff.seed.unwrap_or(0))
    };
    let second = match &step {
        Some(s) => {
            note(&format!("balance: {DIVE_TESTS} test matches after the change"));
            Some(test(s)?)
        }
        None => None,
    };
    note(&format!("balance: done in {:.1} s", t0.elapsed().as_secs_f64()));
    let fair = second.as_ref().map_or(first.fair, |s| s.fair);
    let names = side_names(&setup);
    // which side changed, and how
    let change = step.as_ref().and_then(|s| {
        (0..2).find_map(|side| {
            let (was, now) = (setup.sides[side].len(), s.sides[side].len());
            (was != now).then_some((side, now > was))
        })
    });
    if ctx.json {
        let step_json = match (&step, change) {
            (Some(s), Some((side, more))) => json!({
                "side": side,
                "change": if more { "one_more" } else { "one_fewer" },
                "sides": side_names(s),
                "stage": s.stage,
                "squares": s.squares.iter().map(|q| [q.c, q.r]).collect::<Vec<_>>(),
            }),
            _ => Value::Null,
        };
        say_json(&json!({
            "fight": a.fight.display().to_string(),
            "game": "stage_dive",
            "kind": setup.kind.word(),
            "sides": names,
            "tests": DIVE_TESTS,
            "shares": shares_json(&first),
            "step": step_json,
            "second": second.as_ref().map_or(Value::Null, shares_json),
            "verdict": if fair { "fair" } else { "cant_make" },
        }));
        return Ok(());
    }
    say(&format!("{} test matches: {}", DIVE_TESTS, shares_line(&first, &names)));
    say(&format!(
        "fair ({}): {}",
        band_words(setup.kind),
        if first.fair { "yes" } else { "no" }
    ));
    if let (Some(s), Some((side, more)), Some(second)) = (&step, change, &second) {
        let counts: Vec<String> = s.sides.iter().map(|side| side.len().to_string()).collect();
        say(&format!(
            "Balance (BL2): {} {}: {} on a {n} by {n} stage",
            dive::side_named(&names, side),
            if more { "gets one more" } else { "has one fewer" },
            counts.join(" v "),
            n = s.stage
        ));
        say(&format!("second test: {}", shares_line(second, &side_names(s))));
    }
    say(&if fair {
        "Fair".to_string()
    } else {
        format!("Can't make as Stage Dive: {}", cant_make_words(setup.kind))
    });
    Ok(())
}

/// Each side's fighters by roster key.
fn side_names(s: &DiveSetup) -> Vec<Vec<String>> {
    s.sides
        .iter()
        .map(|side| side.iter().map(|k| k.fighter.to_string()).collect())
        .collect()
}

/// What fair is for a kind of match.
fn band_words(kind: Kind) -> &'static str {
    if kind == Kind::FreeForAll {
        "each fighter within 7 points of an even share"
    } else {
        "each side 40 to 60 % of the decided matches"
    }
}

/// Why a match that is not fair can't be made, by kind.
fn cant_make_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Squads => "still unfair after one step (or the step can't be made)",
        Kind::FreeForAll => "change its places",
        Kind::Duel | Kind::Pairs => "the request waits for boxing or Bar Fight",
    }
}

/// Each side's share of the wins and the matches without a K.O., in words.
fn shares_line(s: &Shares, names: &[Vec<String>]) -> String {
    let each: Vec<String> = s
        .per_side
        .iter()
        .enumerate()
        .map(|(side, share)| format!("{} {:.1} %", dive::side_named(names, side), 100.0 * share))
        .collect();
    format!("{}, no K.O. {:.1} %", each.join(", "), 100.0 * s.no_ko)
}

/// A test's shares as JSON.
fn shares_json(s: &Shares) -> Value {
    json!({
        "per_side": s.per_side.iter().map(|x| num(*x)).collect::<Vec<_>>(),
        "no_ko": num(s.no_ko),
        "fair": s.fair,
    })
}

/// The confirmation figures as JSON.
fn stats_json(s: &Stats) -> Value {
    json!({
        "n": s.n,
        "decided": s.decided,
        "win_share": num(s.win_share),
        "ko_median": num(s.ko_median),
        "ko_p10": num(s.ko_p10),
        "ko_p90": num(s.ko_p90),
        "no_ko_share": num(s.no_ko_share),
        "lead_changes_mean": num(s.lead_changes_mean),
        "fit_rate": num(s.fit_rate),
        "ko_hist": s.ko_hist,
    })
}

/// Stores `h` as the handicap of the fight file at `path`, whose text was `text` when it was read.
fn write_handicap(path: &Path, text: &str, ff: &FightFile, h: [f64; 2]) -> Done {
    let now = std::fs::read_to_string(path)
        .map_err(|e| Fail(format!("the fight file {} cannot be read again ({e}).", path.display())))?;
    if now != text {
        return Err(Fail(format!(
            "the fight file {} was changed while the balance ran, so the handicap was not written; run it again.",
            path.display()
        )));
    }
    let mut want = ff.clone();
    want.handicap = h.to_vec();
    let new_text = set_handicap(text, h)
        .filter(|t| FightFile::parse(t).is_ok_and(|f| f == want))
        .ok_or_else(|| one_line_handicap(path))?;
    let tmp = temp_beside(path);
    let wrote =
        write_whole(&tmp, new_text.as_bytes()).and_then(|()| std::fs::rename(&tmp, path).map_err(|e| e.to_string()));
    if let Err(why) = wrote {
        let _ = std::fs::remove_file(&tmp);
        return Err(Fail(format!(
            "the handicap could not be written into {} ({why}); the file is as it was.",
            path.display()
        )));
    }
    Ok(())
}

/// The refusal of `--write` for a fight file whose handicap is not one line of its own.
fn one_line_handicap(path: &Path) -> Fail {
    Fail(format!(
        "the fight file {} has no line `handicap = [a, b]` of its own before its first table, so --write cannot store \n         the handicap without rewriting the rest of the file; write the handicap on one line (for example \n         handicap = [1.0, 1.0]) and run it again.",
        path.display()
    ))
}

/// `text` with the value of its top-level `handicap = [..]` line replaced by `h`, or `None` when the file has no
/// such line before its first table.
fn set_handicap(text: &str, h: [f64; 2]) -> Option<String> {
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with('[') {
            return None; // the first table: top-level keys end here
        }
        if let Some(rest) = trimmed.strip_prefix("handicap") {
            let rest = rest.trim_start();
            if let Some(value) = rest.strip_prefix('=') {
                let open = line.len() - value.len() + (value.len() - value.trim_start().len());
                if !line[open..].starts_with('[') {
                    return None;
                }
                let close = open + line[open..].find(']')?;
                let mut out = String::with_capacity(text.len() + 16);
                out.push_str(&text[..at + open]);
                out.push_str(&format!("[{:?}, {:?}]", h[0], h[1]));
                out.push_str(&text[at + close + 1..]);
                return Some(out);
            }
        }
        at += line.len();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::set_handicap;

    #[test]
    fn only_the_value_changes() {
        let text = "# notes\nformat = 1\n  handicap   =  [2.0, 0.4]  # tuned\nseed = 1\n[music]\nhandicap = [9.0]\n";
        assert_eq!(
            set_handicap(text, [1.94, 0.39]).as_deref(),
            Some("# notes\nformat = 1\n  handicap   =  [1.94, 0.39]  # tuned\nseed = 1\n[music]\nhandicap = [9.0]\n")
        );
        assert_eq!(
            set_handicap("format = 1\r\nhandicap = [1.0, 1.0]\r\n", [2.0, 3.0]).as_deref(),
            Some("format = 1\r\nhandicap = [2.0, 3.0]\r\n")
        );
        assert_eq!(
            set_handicap("format = 1\n[music]\nhandicap = [1.0, 1.0]\n", [2.0, 3.0]),
            None
        );
        assert_eq!(set_handicap("handicap = [\n 1.0,\n 1.0,\n]\n", [2.0, 3.0]), None);
        assert_eq!(set_handicap("handicaps = 3\n", [2.0, 3.0]), None);
    }
}
