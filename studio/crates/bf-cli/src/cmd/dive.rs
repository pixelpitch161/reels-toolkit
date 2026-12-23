//! What the commands share for a Stage Dive file (`game = "stage_dive"`, design
//! `docs/studio/2026-12-17-stage-dive-design.md`): its set-up, the words for its sides and fighters, a turn as one
//! line, the story and verdict as text and JSON, and the hash of a match.
//!
//! A Stage Dive is played from its seed: it has no recordings, so `--rec` is boxing's alone. Sides are named by
//! letter (A, B, then C to F in a Free For All) and fighters by their side's letter, with their place in the side
//! when it has more than one ("A2 FLUTE").

use std::path::Path;

use bf_core::fightfile::{FightFile, Game};
use bf_stagedive::kit::Level;
use bf_stagedive::lineup::Kind;
use bf_stagedive::play::{Setup, run};
use bf_stagedive::power::What;
use bf_stagedive::record::{Match, Turn, TurnPlay};
use bf_stagedive::stage::Sq;
use bf_stagedive::world::MoveEnd;
use bf_story::{Candidate, TurnMark};
use serde_json::{Value, json};

use crate::{Done, Fail, num, secs};

/// Checks a Stage Dive file as this app reads it: Stage Dive's moves for everyone in it, then every check of the fight
/// file, with this app's fighter names.
pub fn checked(ff: &FightFile, path: &Path) -> Done {
    bf_content::check_moves(ff)
        .and_then(|()| Ok(ff.validate(&bf_content::name_status)?))
        .map_err(|e| Fail(format!("{}: {e}.", path.display())))
}

/// Refuses `--rec` for a Stage Dive, which is played from its seed.
pub fn no_recording(path: &Path, rec: Option<&Path>) -> Done {
    if rec.is_some() {
        return Err(Fail(format!(
            "{} is a Stage Dive, which has no recordings: give --seed N instead.",
            path.display()
        )));
    }
    Ok(())
}

/// The set-up of the file played from `seed` (the file has passed [`checked`]).
pub fn setup(ff: &FightFile, path: &Path, seed: u64) -> Result<Setup, Fail> {
    Setup::from_fight_file(ff, seed).map_err(|e| Fail(format!("{}: {e}.", path.display())))
}

/// The match of `seed` under the file; `record` keeps the steps and the floor.
pub fn play(ff: &FightFile, path: &Path, seed: u64, record: bool) -> Result<Match, Fail> {
    Ok(run(&setup(ff, path, seed)?, record))
}

/// A side's letter: A, B, C...
pub fn letter(side: usize) -> char {
    char::from(b'A' + u8::try_from(side.min(25)).unwrap_or(25))
}

/// A side in words: its instrument ("FLUTE"), how many of it in a squad ("FLUTE x3"), or a mixed pair's two
/// ("FLUTE and CLARINET").
pub fn side_words(names: &[String]) -> String {
    match names {
        [one] => one.clone(),
        [first, ..] if names.iter().all(|n| n == first) => format!("{first} x{}", names.len()),
        _ => names.join(" and "),
    }
}

/// A side by letter and words: "A (FLUTE x3)".
pub fn side_named(sides: &[Vec<String>], side: usize) -> String {
    let words = sides.get(side).map_or_else(|| "?".to_string(), |s| side_words(s));
    format!("{} ({words})", letter(side))
}

/// The kind of match in words.
pub fn kind_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Duel => "one on one, best of three",
        Kind::Squads => "squads",
        Kind::Pairs => "mixed pairs",
        Kind::FreeForAll => "Free For All",
    }
}

/// A fighter of the match by side and place: "A FLUTE" alone on its side, "B2 EUPHONIUM" in a side of more.
pub fn fighter_label(m: &Match, f: usize) -> String {
    let Some(info) = m.fighters.get(f) else {
        return "?".to_string();
    };
    let side: Vec<usize> = (0..m.fighters.len())
        .filter(|&g| m.fighters[g].side == info.side)
        .collect();
    let letter = letter(usize::from(info.side));
    if side.len() > 1 {
        let place = side.iter().position(|&g| g == f).unwrap_or(0) + 1;
        format!("{letter}{place} {}", info.name)
    } else {
        format!("{letter} {}", info.name)
    }
}

/// Where a fighter went off from its last square `over` on a stage of side `n`: into a hole, or over the front or a
/// side (a front corner counts as the front).
fn off_where(over: Sq, hole: bool, n: u8) -> &'static str {
    let last = i8::try_from(n).unwrap_or(i8::MAX) - 1;
    if hole {
        "into a hole"
    } else if over.r == last {
        "off the front"
    } else if over.c == 0 {
        "off the left"
    } else if over.c == last {
        "off the right"
    } else {
        "off the stage"
    }
}

/// A special's level as the strip and the lines show it.
fn level_word(level: Level) -> &'static str {
    match level {
        Level::Lv2 => "LV2",
        Level::Lv3 => "LV3",
        Level::Low => "LOW",
    }
}

/// One turn as one line: "t13 A1 FLUTE walks 2, shoves B2 EUPHONIUM off the front", "t8 A1 FLUTE walks 2, fires LV2
/// FLUTTER TONGUE: B3 EUPHONIUM 2, B3 EUPHONIUM off the front". The fighters the play moved
/// follow its verb (how far, "holds" when it did not move them, or where they went off); fighters that went off
/// otherwise that turn (a sticky's pop, a square giving way) come after a semicolon.
pub fn turn_line(m: &Match, t: &Turn) -> String {
    let head = format!("t{}", t.n);
    match &t.play {
        TurnPlay::RoundCard { round, score } => {
            return format!("{head} round card: round {round}, A {} B {}", score[0], score[1]);
        }
        TurnPlay::Over => {
            let mut line = format!("{head} {}: no play", letter(usize::from(t.side)));
            push_outs(&mut line, m, t, &[]);
            return line;
        }
        _ => {}
    }
    let Some(mover) = t.mover else {
        return format!("{head} {}: no mover", letter(usize::from(t.side)));
    };
    let walk = match t.steps.len() {
        0 => "stays".to_string(),
        k => format!("walks {k}"),
    };
    let verb = match &t.play {
        TurnPlay::Special { level, name, .. } => format!("fires {} {name}", level_word(*level)),
        TurnPlay::Nobody => "pushes at nobody".to_string(),
        _ => "shoves".to_string(),
    };
    let mut objects: Vec<String> = Vec::new();
    let mut said: Vec<usize> = Vec::new();
    for e in &t.events {
        let moved = match &e.what {
            What::Moved(mv) | What::Thrown(mv) => vec![mv],
            What::Rewound(all) => all.iter().collect(),
            _ => continue,
        };
        for mv in moved.into_iter().filter(|mv| mv.who != mover) {
            let how = match &mv.end {
                MoveEnd::Out { over, hole } => off_where(*over, *hole, m.stage).to_string(),
                MoveEnd::Held | MoveEnd::Decoyed | MoveEnd::Bounced => "holds".to_string(),
                _ if mv.path.len() <= 1 => "holds".to_string(),
                _ => (mv.path.len() - 1).to_string(),
            };
            objects.push(format!("{} {how}", fighter_label(m, mv.who)));
            if matches!(mv.end, MoveEnd::Out { .. }) {
                said.push(mv.who);
            }
        }
    }
    let mut line = format!("{head} {} {walk}, {verb}", fighter_label(m, mover));
    if !objects.is_empty() {
        // a special's name ends before the fighters it moved
        line.push_str(if matches!(t.play, TurnPlay::Special { .. }) {
            ": "
        } else {
            " "
        });
        line.push_str(&objects.join(", "));
    }
    push_outs(&mut line, m, t, &said);
    line
}

/// Adds the turn's dives not yet said to `line`, after a semicolon.
fn push_outs(line: &mut String, m: &Match, t: &Turn, said: &[usize]) {
    let rest: Vec<String> = t
        .outs
        .iter()
        .filter(|o| !said.contains(&o.who))
        .map(|o| {
            format!(
                "{} goes {}",
                fighter_label(m, o.who),
                off_where(o.over, o.hole, m.stage)
            )
        })
        .collect();
    if !rest.is_empty() {
        line.push_str("; ");
        line.push_str(&rest.join(", "));
    }
}

/// The turn strip as text, from the story's turn marks (the app's timeline reads the same marks), one word a mark:
/// the side's letter, then `2`, `3` or `L` for a special (LV2, LV3, LOW), `.` for a push that moved or put out
/// someone or `-` for one that did neither, then an `x` for each fighter the turn's play put out (a sticky's pop and
/// a square giving way count in the turn that stuck or cracked it); `|` is a one on one's round card. A turn with no
/// play has no mark.
pub fn strip(marks: &[TurnMark]) -> String {
    let words: Vec<String> = marks
        .iter()
        .map(|t| {
            if t.lost {
                return "|".to_string();
            }
            let mark = match &t.special {
                Some((2, _)) => "2",
                Some((3, _)) => "3",
                Some(_) => "L",
                None if t.damage > 0.0 || t.pops > 0 => ".",
                None => "-",
            };
            format!(
                "{}{mark}{}",
                letter(usize::from(t.side)),
                "x".repeat(usize::from(t.pops))
            )
        })
        .collect();
    words.join(" ")
}

/// What the strip's marks mean.
pub const STRIP_KEY: &str = "(a turn is its side, then . a push, 2 3 or L a special, - nobody moved; x a fighter it \
                             put off; | a round card)";

/// The outcome in words: "A (FLUTE x3) wins by K.O. at 50.67 s with 2 left on the stage", or no K.O.
pub fn outcome(c: &Candidate, sides: &[Vec<String>]) -> String {
    match (c.story.winner, c.story.t_ko) {
        (Some(w), Some(t)) => format!(
            "{} wins by K.O. at {} with {} left on the stage",
            side_named(sides, w),
            secs(t),
            c.story.winner_hp
        ),
        _ => "no K.O.: the turns run out".to_string(),
    }
}

/// A judged match in lines of text: who fought, the outcome, the lead, the longest wait for a dive, the specials
/// fired first, the LOWs and the verdict; with the match, the rounds of a one on one and the turn strip.
pub fn story_lines(c: &Candidate, m: Option<&Match>, ff: &FightFile, kind: Kind) -> Vec<String> {
    let sides = &ff.dive.sides;
    let st = &c.story;
    let all: Vec<String> = (0..sides.len()).map(|s| side_named(sides, s)).collect();
    let mut out = vec![
        format!("{} ({}), seed {}", all.join(" against "), kind_words(kind), st.seed),
        outcome(c, sides),
    ];
    if let Some(m) = m.filter(|m| !m.rounds.is_empty()) {
        let rounds: Vec<String> = m.rounds.iter().map(|&w| letter(usize::from(w)).to_string()).collect();
        out.push(format!("rounds won: {}", rounds.join(", ")));
    }
    out.push(if kind == Kind::FreeForAll {
        "lead changes: none (a Free For All has no lead)".to_string()
    } else if st.lc_t.is_empty() {
        format!("lead changes: {}", st.lead_changes)
    } else {
        let times: Vec<String> = st.lc_t.iter().map(|t| secs(*t)).collect();
        format!("lead changes: {} (at {})", st.lead_changes, times.join(", "))
    });
    out.push(format!("longest time without a dive: {}", secs(st.max_gap)));
    let firsts: Vec<String> = st
        .firsts
        .iter()
        .map(|(t, side, name)| format!("{} {} {name}", secs(*t), letter(*side)))
        .collect();
    out.push(format!(
        "first specials: {}",
        if firsts.is_empty() {
            "none".to_string()
        } else {
            firsts.join("; ")
        }
    ));
    out.push(format!(
        "LOWs fired: {}",
        if st.lows.is_empty() {
            "none".to_string()
        } else {
            st.lows.join(", ")
        }
    ));
    let v = &c.verdict;
    out.push(if v.fits {
        format!("fits the series: yes, story score {:.2}", v.score)
    } else {
        format!(
            "fits the series: no ({}), story score {:.2}",
            v.misses.join("; "),
            v.score
        )
    });
    // the marks' squares need the recorded match's paths
    if m.is_some() {
        out.push(format!("turn strip: {}", strip(&st.turns)));
        out.push(STRIP_KEY.to_string());
    }
    out
}

/// A judged match as a JSON object; with the match, its rounds, turn strip and turns too.
pub fn story_json(c: &Candidate, m: Option<&Match>, ff: &FightFile, kind: Kind) -> Value {
    let st = &c.story;
    let firsts: Vec<Value> = st
        .firsts
        .iter()
        .map(|(t, side, name)| json!({"t": num(*t), "side": *side, "special": name}))
        .collect();
    let mut v = json!({
        "seed": st.seed,
        "game": Game::StageDive.word(),
        "kind": kind.word(),
        "sides": ff.dive.sides,
        "winner": st.winner,
        "winner_side": st.winner.map(|w| letter(w).to_string()),
        "t_ko": st.t_ko.map(num),
        "lead_changes": st.lead_changes,
        "lead_change_times": st.lc_t.iter().map(|t| num(*t)).collect::<Vec<_>>(),
        "winners_left": num(st.winner_hp),
        "max_gap": num(st.max_gap),
        "firsts": firsts,
        "lows": st.lows,
        "fits": c.verdict.fits,
        "score": num(c.verdict.score),
        "misses": c.verdict.misses,
    });
    if let (Some(m), Some(obj)) = (m, v.as_object_mut()) {
        let turns: Vec<Value> = m.turns.iter().map(|t| turn_json(m, t)).collect();
        obj.insert("rounds".into(), json!(m.rounds));
        obj.insert("strip".into(), json!(strip(&st.turns)));
        obj.insert("turns".into(), Value::Array(turns));
    }
    v
}

/// One turn for the story's JSON: who moved, what it played and who went off.
fn turn_json(m: &Match, t: &Turn) -> Value {
    let (play, special) = match &t.play {
        TurnPlay::Move => ("push", None),
        TurnPlay::Special { level, name, .. } => (level_word(*level), Some(name.clone())),
        TurnPlay::Nobody => ("nobody", None),
        TurnPlay::RoundCard { .. } => ("round_card", None),
        TurnPlay::Over => ("over", None),
    };
    let outs: Vec<Value> = t
        .outs
        .iter()
        .map(|o| json!({"t": num(o.t), "who": o.who, "name": fighter_label(m, o.who), "by": o.by}))
        .collect();
    json!({
        "n": t.n,
        "round": t.round,
        "side": t.side,
        "t_start": num(t.t_start),
        "mover": t.mover,
        "mover_name": t.mover.map(|f| fighter_label(m, f)),
        "play": play,
        "special": special,
        "outs": outs,
        "line": turn_line(m, t),
    })
}

/// The match as JSON text, as `sim --out` writes it and `hash` hashes it.
pub fn match_json(m: &Match) -> Result<Value, Fail> {
    serde_json::to_value(m).map_err(|e| Fail(format!("the match could not be written as JSON ({e}).")))
}

/// The match's hash: the first 8 bytes of the SHA-256 of its JSON (compact, the fields in the record's order), in
/// hex, as [`crate::match_hash`] hashes a Bar Fight's. Two PCs or two builds with the same hash played the same match.
pub fn match_hash(m: &Match) -> Result<String, Fail> {
    let bytes = serde_json::to_vec(m).map_err(|e| Fail(format!("the match could not be written as JSON ({e}).")))?;
    Ok(crate::match_hash(&bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sides_read_plainly() {
        let s = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
        assert_eq!(side_words(&s(&["FLUTE"])), "FLUTE");
        assert_eq!(side_words(&s(&["FLUTE", "FLUTE", "FLUTE"])), "FLUTE x3");
        assert_eq!(side_words(&s(&["FLUTE", "CLARINET"])), "FLUTE and CLARINET");
        let sides = vec![s(&["FLUTE", "FLUTE"]), s(&["TUBA", "TUBA"])];
        assert_eq!(side_named(&sides, 1), "B (TUBA x2)");
        assert_eq!(letter(0), 'A');
        assert_eq!(letter(5), 'F');
        assert_eq!(off_where(Sq::new(2, 4), false, 5), "off the front");
        assert_eq!(off_where(Sq::new(0, 2), false, 5), "off the left");
        assert_eq!(off_where(Sq::new(4, 0), false, 5), "off the right");
        assert_eq!(off_where(Sq::new(2, 2), true, 5), "into a hole");
    }
}
