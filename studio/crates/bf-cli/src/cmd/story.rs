//! `ballfight story <fight.toml> [--seed N | --rec F]`: the story of one fight and whether it fits the series.
//!
//! A Stage Dive file plays the seed's match and judges it by Stage Dive's beat sheet; the text ends with its turn
//! strip.

use std::path::PathBuf;

use bf_core::fightfile::{FightFile, Game};
use bf_core::recording::Recording;
use bf_story::{BeatSheet, DiveSheet, Story, Verdict, judge_dive, score, story};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{
    Ctx, Done, Fail, content_checked, fighters, num, read_fight, say, say_json, secs, seed_of, stopped, the_fight,
};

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
    let (ff, _) = read_fight(&a.fight)?;
    if ff.game == Game::StageDive {
        return run_dive(a, ctx, &ff);
    }
    content_checked(&ff, &a.fight)?;
    let rec = the_fight(&ff, &a.fight, a.rec.as_deref(), a.seed, false)?;
    stopped(ctx, "the story")?;
    let (st, verdict) = judge(&ff, &rec)?;
    if ctx.json {
        say_json(&story_json(&st, &verdict, &ff.fighters));
    } else {
        for line in story_lines(&st, &verdict, &ff) {
            say(&line);
        }
    }
    Ok(())
}

/// A Stage Dive file's story: the match of the seed, judged by Stage Dive's beat sheet, with its turn strip.
fn run_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    dive::no_recording(&a.fight, a.rec.as_deref())?;
    dive::checked(ff, &a.fight)?;
    let seed = seed_of(ff, &a.fight, a.seed)?;
    // recorded, so each turn's line in the JSON has its steps
    let m = dive::play(ff, &a.fight, seed, true)?;
    stopped(ctx, "the story")?;
    let c = judge_dive(&m, &DiveSheet::new());
    if ctx.json {
        say_json(&dive::story_json(&c, Some(&m), ff, m.kind));
    } else {
        for line in dive::story_lines(&c, Some(&m), ff, m.kind) {
            say(&line);
        }
    }
    Ok(())
}

/// The story of `rec` under the series' beat sheet for the fight file's two fighters, and its verdict.
pub fn judge(ff: &FightFile, rec: &Recording) -> Result<(Story, Verdict), Fail> {
    let cfg = fighters(ff)?;
    let sheet = BeatSheet::for_fight(cfg, ff.bold()).shown_hp(ff.hp_shown());
    // the low moves by the names this fight shows them by (a rework may have renamed one)
    let lows = [rec.move_shown(0, &cfg[0].low.name), rec.move_shown(1, &cfg[1].low.name)];
    let st = story(rec, &ff.grid(), &sheet, lows);
    let verdict = score(&st, &sheet);
    Ok((st, verdict))
}

/// The name of fighter `k`.
fn name(names: &[String], k: usize) -> &str {
    names.get(k).map_or("?", String::as_str)
}

/// A story and its verdict as a JSON object.
pub fn story_json(st: &Story, v: &Verdict, names: &[String]) -> Value {
    let firsts: Vec<Value> = st
        .firsts
        .iter()
        .map(|(t, who, ability)| json!({"t": num(*t), "fighter": *who, "fighter_name": name(names, *who), "ability": ability}))
        .collect();
    json!({
        "seed": st.seed,
        "fighters": names,
        "winner": st.winner,
        "winner_name": st.winner.map(|w| name(names, w)),
        "t_ko": st.t_ko.map(num),
        "lead_changes": st.lead_changes,
        "lead_change_times": st.lc_t.iter().map(|t| num(*t)).collect::<Vec<_>>(),
        "winner_hp": num(st.winner_hp),
        "max_gap": num(st.max_gap),
        "firsts": firsts,
        "lows": st.lows,
        "fits": v.fits,
        "score": num(v.score),
        "misses": v.misses,
    })
}

/// A story and its verdict in lines of text; the HP as the fight `ff` shows them.
pub fn story_lines(st: &Story, v: &Verdict, ff: &FightFile) -> Vec<String> {
    let names = &ff.fighters;
    let mut out = vec![format!(
        "{} against {}, seed {}",
        name(names, 0),
        name(names, 1),
        st.seed
    )];
    out.push(match (st.winner, st.t_ko) {
        (Some(w), Some(t)) => format!(
            "{} wins by K.O. at {} with {:.1} HP left",
            name(names, w),
            secs(t),
            st.winner_hp * ff.hp_shown()
        ),
        _ => "no K.O.: the fight runs out of time".to_string(),
    });
    let times: Vec<String> = st.lc_t.iter().map(|t| secs(*t)).collect();
    out.push(if times.is_empty() {
        format!("lead changes: {}", st.lead_changes)
    } else {
        format!("lead changes: {} (at {})", st.lead_changes, times.join(", "))
    });
    out.push(format!("longest time without a hit: {}", secs(st.max_gap)));
    let firsts: Vec<String> = st
        .firsts
        .iter()
        .map(|(t, who, ability)| format!("{} {} {ability}", secs(*t), name(names, *who)))
        .collect();
    out.push(format!(
        "first abilities: {}",
        if firsts.is_empty() {
            "none".to_string()
        } else {
            firsts.join("; ")
        }
    ));
    out.push(if v.fits {
        format!("fits the series: yes, story score {:.2}", v.score)
    } else {
        format!(
            "fits the series: no ({}), story score {:.2}",
            v.misses.join("; "),
            v.score
        )
    });
    out
}

#[cfg(test)]
mod tests {
    use bf_core::event::Value;
    use bf_core::fightfile::REWORK;

    use super::*;

    /// A rework fight's story knows a move its rework renamed (the HORN's FINAL FLICK is FLASHOVER from its second
    /// form on), and says the winner's HP as the fight shows it, in 1000 (review of 2026-12-16).
    #[test]
    fn the_story_of_a_rework_fight_knows_its_moves_and_its_hp() {
        let mut ff = bf_content::starter("HORN", "TRUMPET").expect("a starter fight");
        ff.pair_rules.insert("rework".into(), Value::Int(REWORK));
        ff.pair_rules
            .insert("forms".into(), Value::List(vec![Value::Int(2), Value::Int(1)]));
        let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
        let low = |rec: &Recording| {
            rec.events
                .iter()
                .any(|e| e.kind == "ability" && matches!(e.fields.get(1), Some(Value::Str(n)) if n == "FLASHOVER"))
        };
        let rec = (1..200)
            .map(|seed| bf_sim::run(&bf_sim::Setup { seed, ..base.clone() }, false).expect("a fight"))
            .find(|r| r.t_ko.is_some() && low(r))
            .expect("a fight with the low move and a K.O.");
        let Ok((st, verdict)) = judge(&ff, &rec) else {
            panic!("no story");
        };
        assert!(st.lows.contains(&"FLASHOVER".to_string()), "{:?}", st.lows);
        let said = story_lines(&st, &verdict, &ff).join("\n");
        assert!(
            said.contains(&format!("with {:.1} HP left", st.winner_hp * 10.0)),
            "{said}"
        );
    }
}
