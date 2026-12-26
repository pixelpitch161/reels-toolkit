//! `ballfight story <fight.toml> [--seed N | --rec F]`: the story of one fight and whether it fits the series.
//!
//! A Bar Fight (`game = "bar_fight"`) is the match of the seed, read and judged against Bar Fight's beat sheet
//! (`bf_story::bar`), its turns drawn as a text turn strip ([`turn_strip`]); `--rec` reads boxing recordings and is
//! refused for it.
//!
//! A Stage Dive file plays the seed's match and judges it by what Find fights asks of a Stage Dive
//! (`bf_story::stage_dive`); the text ends with its turn strip.

use std::path::PathBuf;

use bf_barfight::Match;
use bf_core::fightfile::{FightFile, Game};
use bf_core::recording::Recording;
use bf_story::{BarSheet, BeatSheet, Story, Verdict, score, stage_dive as dive_story, story};
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{Ctx, Done, Fail, fighters, load_game, num, say, say_json, secs, seed_of, stopped, the_fight};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N", conflicts_with = "rec")]
    seed: Option<u64>,
    /// Read this recording instead of fighting the seed (Boxing only).
    #[arg(long, value_name = "FILE")]
    rec: Option<PathBuf>,
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let ff = load_game(&a.fight)?;
    match ff.game {
        Game::Boxing => boxing(a, ctx, &ff),
        Game::BarFight => bar_fight(a, ctx, &ff),
        Game::StageDive => stage_dive(a, ctx, &ff),
    }
}

/// `story` of a boxing fight: the recording's, or the seed's.
fn boxing(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let rec = the_fight(ff, &a.fight, a.rec.as_deref(), a.seed, false)?;
    stopped(ctx, "the story")?;
    let (st, verdict) = judge(ff, &rec)?;
    if ctx.json {
        say_json(&story_json(&st, &verdict, &ff.fighters));
    } else {
        for line in story_lines(&st, &verdict, ff) {
            say(&line);
        }
    }
    Ok(())
}

/// `story` of a Bar Fight: the match of the seed, its story and verdict against Bar Fight's beat sheet, and its turn
/// strip.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    if a.rec.is_some() {
        return Err(Fail(format!(
            "{} is a Bar Fight, which is fought from its seed, and --rec reads a boxing recording; give --seed N \
             or leave both out for the fight file's seed.",
            a.fight.display()
        )));
    }
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = crate::bar_match(ff, &a.fight, seed, false)?;
    stopped(ctx, "the story")?;
    let sheet = BarSheet::new();
    let c = bf_story::bar::judge(&m, &sheet);
    if ctx.json {
        say_json(&bar_story_json(&c.story, &c.verdict, &ff.fighters, &sheet));
    } else {
        for line in bar_story_lines(&c.story, &c.verdict, &m, &sheet) {
            say(&line);
        }
    }
    Ok(())
}

/// `story` of a Stage Dive: the match of the seed, judged as Find fights judges it, with its turn strip.
fn stage_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    dive::no_recording(&a.fight, a.rec.as_deref())?;
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = dive::play(ff, &a.fight, seed)?;
    stopped(ctx, "the story")?;
    let c = dive_story::judge(&m, &dive_story::Sheet::new());
    if ctx.json {
        say_json(&dive::story_json(&c, Some(&m), ff));
    } else {
        for line in dive::story_lines(&c, &m, ff) {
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

/// A Bar Fight's story and verdict as a JSON object: boxing's keys ([`story_json`]) but its longest time without a
/// hit (`max_gap`), with the game, each special's first use, the winner's HP as the match shows them (a side has 1000)
/// and the turn strip.
pub fn bar_story_json(st: &Story, v: &Verdict, names: &[String], sheet: &BarSheet) -> Value {
    let firsts: Vec<Value> = st
        .firsts
        .iter()
        .map(|(t, who, special)| json!({"t": num(*t), "fighter": *who, "fighter_name": name(names, *who), "special": special}))
        .collect();
    json!({
        "game": Game::BarFight.word(),
        "seed": st.seed,
        "fighters": names,
        "winner": st.winner,
        "winner_name": st.winner.map(|w| name(names, w)),
        "t_ko": st.t_ko.map(num),
        "lead_changes": st.lead_changes,
        "lead_change_times": st.lc_t.iter().map(|t| num(*t)).collect::<Vec<_>>(),
        "winner_hp": num(st.winner_hp * sheet.hp_x),
        "firsts": firsts,
        "lows": st.lows,
        "turn_strip": turn_strip(st),
        "fits": v.fits,
        "score": num(v.score),
        "misses": v.misses,
    })
}

/// A Bar Fight's story and verdict in lines of text, its K.O. turn named as the fight cards name it
/// ([`crate::ko_turn`]; the match `m` they were read from names it where the story cannot), then its turn strip
/// ([`turn_strip`]) and what the strip's marks mean.
pub fn bar_story_lines(st: &Story, v: &Verdict, m: &Match, sheet: &BarSheet) -> Vec<String> {
    let names = &m.names;
    let mut out = vec![format!(
        "{} against {}, {} a side, seed {}",
        name(names, 0),
        name(names, 1),
        m.settings.balls,
        st.seed
    )];
    out.push(match (st.winner, crate::ko_turn(st).or(m.ko_turn), st.t_ko) {
        (Some(w), Some(n), Some(t)) => format!(
            "{} wins by K.O. in turn {n} at {} with {:.0} HP left",
            name(names, w),
            secs(t),
            st.winner_hp * sheet.hp_x
        ),
        _ => "no K.O.: the turns run out".to_string(),
    });
    let times: Vec<String> = st.lc_t.iter().map(|t| secs(*t)).collect();
    out.push(if times.is_empty() {
        format!("lead changes: {}", st.lead_changes)
    } else {
        format!("lead changes: {} (at {})", st.lead_changes, times.join(", "))
    });
    let firsts: Vec<String> = st
        .firsts
        .iter()
        .map(|(t, who, special)| format!("{} {} {special}", secs(*t), name(names, *who)))
        .collect();
    out.push(format!(
        "first specials: {}",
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
    out.push(format!("turn strip: {}", turn_strip(st)));
    out.push(
        "  (a turn: its side and the HP it took; o a pop, * a special, K the K.O., . only cover, - a lost turn)"
            .to_string(),
    );
    out
}

/// A Bar Fight's turns in one line of text, as the fight cards' line draws them (design 8.4, LN2): for each turn its
/// side (`A` or `B`) and the HP its shot took (`A212`), `.` for one that only hit cover and `-` for a lost turn, then
/// an `o` for each ball it popped, `*` for a special and `K` for the K.O. (`A212o*K`).
pub fn turn_strip(st: &Story) -> String {
    let cells: Vec<String> = st
        .turns
        .iter()
        .map(|t| {
            let mut cell = String::from(if t.side == 0 { "A" } else { "B" });
            if t.lost {
                cell.push('-');
            } else if t.cover_only {
                cell.push('.');
            } else {
                cell.push_str(&format!("{:.0}", t.damage));
            }
            cell.push_str(&"o".repeat(usize::from(t.pops)));
            if t.special.is_some() {
                cell.push('*');
            }
            if t.ko {
                cell.push('K');
            }
            cell
        })
        .collect();
    cells.join(" ")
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

    /// A Bar Fight's turn strip: a cell a turn, its side and the HP it took, then an `o` a pop, `*` a special and `K`
    /// the K.O.; a turn that only touched cover and a lost turn show no HP.
    #[test]
    fn the_turn_strip_draws_each_turn() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights/bar/trumpet_vs_tuba.toml");
        let ff = crate::load_fight(&path).expect("the sample loads");
        let m = crate::bar_match(&ff, &path, 7, false).expect("the sample is fought");
        let mut st = bf_story::bar_story(&m);
        let mark = |side: u8, damage: f64, pops: u8| bf_story::TurnMark {
            t: 0.0,
            side,
            ball: 0,
            damage,
            friendly: 0.0,
            pops,
            own_pops: 0,
            glasses: 0,
            struck: None,
            special: None,
            ko: false,
            cover_only: false,
            lost: false,
        };
        let fired = || Some((2, "FANFARE".to_string()));
        st.turns = vec![
            mark(0, 194.4, 0),
            mark(1, 98.0, 0),
            bf_story::TurnMark {
                cover_only: true,
                ..mark(0, 0.0, 0)
            },
            bf_story::TurnMark {
                special: fired(),
                ..mark(1, 209.0, 0)
            },
            bf_story::TurnMark {
                lost: true,
                ..mark(0, 0.0, 0)
            },
            bf_story::TurnMark {
                special: fired(),
                ..mark(1, 27.0, 1)
            },
            bf_story::TurnMark {
                special: fired(),
                ko: true,
                ..mark(0, 182.0, 2)
            },
        ];
        assert_eq!(turn_strip(&st), "A194 B98 A. B209* A- B27o* A182oo*K");
    }

    /// A Bar Fight's story names its K.O. turn as the fight cards and its turn strip do: the turn whose shot made the
    /// K.O., which is the turn that left the damage where damage left on a ball goes off at the next turn's aim and
    /// makes it there (final review A, Minor 1).
    #[test]
    fn a_bar_fights_story_names_the_ko_turn_as_the_cards_do() {
        let sheet = BarSheet::new();
        let lines = |m: &Match| {
            let c = bf_story::bar::judge(m, &sheet);
            (bar_story_lines(&c.story, &c.verdict, m, &sheet), turn_strip(&c.story))
        };
        use crate::bar_matches::{first, sample, sticky, went_off};
        let told = |m: &Match| {
            let winner = m.names[m.winner.expect("a winner").index()].clone();
            (winner, m.ko_turn.expect("a K.O."))
        };
        // damage left in one turn goes off at the next one's aim and makes the K.O.: it is the turn's that left it
        let m = first(sticky, went_off);
        let ((said, strip), (winner, n)) = (lines(&m), told(&m));
        let (left, aim) = (n - 1, secs(m.clock.t_aim(n)));
        let ko = format!("{winner} wins by K.O. in turn {left} at {aim} with ");
        assert!(said[1].starts_with(&ko), "{}", said[1]);
        let cells: Vec<&str> = strip.split(' ').collect();
        assert_eq!(cells.len(), left as usize, "{strip}");
        assert!(cells[left as usize - 1].ends_with('K'), "{strip}");
        // a K.O. by its own turn's shot counts on that turn's one
        let m = first(sample, |m| m.winner.is_some() && !went_off(m));
        let ((said, _), (winner, n)) = (lines(&m), told(&m));
        let ko = format!("{winner} wins by K.O. in turn {n} at {} with ", secs(m.clock.t_one(n)));
        assert!(said[1].starts_with(&ko), "{}", said[1]);
    }
}
