//! What the commands share for a Stage Dive file (`game = "stage_dive"`, design
//! `docs/studio/2026-12-23-stage-dive-full-health-design.md`): its set-up, the words for its sides and fighters, a turn
//! as one line, the story and verdict as text and JSON, and the hash of a match.
//!
//! A Stage Dive is played from its seed: it has no recordings, so `--rec` is boxing's alone. Sides are named by
//! letter (A, B, then C to F in a Free For All) and fighters by their side's letter, with their place in the side
//! when it has more than one ("A2 FLUTE").

use std::path::Path;

use bf_core::fightfile::{FightFile, Game, OWN_STAGE};
use bf_core::roster::shown_name;
use bf_dive::kit::Slot;
use bf_dive::lineup::Kind;
use bf_dive::play::run;
use bf_dive::record::{Match, Play, Turn};
use bf_dive::setup::Setup;
use bf_dive::stage::ready;
use bf_story::stage_dive::{Mark, marks, tags};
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

/// The match of `seed` under the file.
pub fn play(ff: &FightFile, path: &Path, seed: u64) -> Result<Match, Fail> {
    Ok(run(&setup(ff, path, seed)?))
}

/// When the last knock-out of the match lands, for a command that makes something of its video; refused when nobody
/// wins it.
pub fn won(m: &Match) -> Result<f64, Fail> {
    m.t_ko().ok_or_else(|| {
        Fail(format!(
            "seed {} has no winner before the video ends, so it has no video; choose another seed (ballfight search \
             lists seeds that fit).",
            m.seed
        ))
    })
}

/// A side's letter: A, B, C...
pub fn letter(side: usize) -> char {
    char::from(b'A' + u8::try_from(side.min(25)).unwrap_or(25))
}

/// A side in words: its instrument ("FLUTE"), how many of it ("FLUTE x3"), or a mixed team's ("FLUTE and CLARINET",
/// "FLUTE, TUBA and HARP").
pub fn side_words(names: &[String]) -> String {
    match names {
        [first, rest @ ..] if !rest.is_empty() && rest.iter().all(|n| n == first) => {
            format!("{first} x{}", names.len())
        }
        [all @ .., last] if !all.is_empty() => format!("{} and {last}", all.join(", ")),
        _ => names.concat(),
    }
}

/// A side by letter and words: "A (FLUTE x3)".
pub fn side_named(sides: &[Vec<String>], side: usize) -> String {
    let words = sides.get(side).map_or_else(|| "?".to_string(), |s| side_words(s));
    format!("{} ({words})", letter(side))
}

/// The kind of match and its stage in words: "3 v 3 on Twin islands".
fn kind_words(ff: &FightFile) -> String {
    let dive = &ff.dive;
    let heads = |side: usize| dive.sides.get(side).map_or(0, Vec::len);
    let kind = match Kind::from_word(&dive.kind) {
        Some(Kind::Duel) => "one on one".to_string(),
        Some(Kind::FreeForAll) => format!("Free For All of {}", dive.sides.len()),
        _ => format!("{} v {}", heads(0), heads(1)),
    };
    let stage = match ready(&dive.stage) {
        Some(r) => r.name,
        None if dive.stage != OWN_STAGE => "the plain square",
        None if dive.name.is_empty() => "a stage of its own",
        None => &dive.name,
    };
    format!("{kind} on {stage}")
}

/// A fighter of the match by side and place: "A FLUTE" alone on its side, "B2 EUPHONIUM" in a side of more.
pub fn fighter_label(m: &Match, f: usize) -> String {
    let Some(info) = m.fighters.get(f) else {
        return "?".to_string();
    };
    let (letter, name) = (letter(info.side.into()), shown_name(&info.name));
    if m.of_side(info.side).count() > 1 {
        let place = m.of_side(info.side).position(|g| g == f).unwrap_or(0) + 1;
        format!("{letter}{place} {name}")
    } else {
        format!("{letter} {name}")
    }
}

/// A move's kind as the lines show it, a special by its level.
fn slot_word(slot: Slot) -> &'static str {
    match slot {
        Slot::Ability => "ability",
        Slot::Lv2 => "LV2",
        Slot::Lv3 => "LV3",
        Slot::Low => "LOW",
    }
}

/// One turn as one line: "t13 A1 FLUTE walks 2, plays LV2 FLUTTER TONGUE: B3 EUPHONIUM -120, B1 EUPHONIUM -88; B3
/// EUPHONIUM is out". The fighters its move hurts follow the move's name. Whom somebody else's hurts in it, who gets
/// some health back and who goes out come after semicolons.
pub fn turn_line(m: &Match, turn: &Turn, mark: &Mark) -> String {
    let who = fighter_label(m, turn.who);
    let mut line = match turn.steps {
        _ if turn.play == Play::Missed => format!("t{} {who} misses its turn", turn.sn),
        0 => format!("t{} {who} stays", turn.sn),
        k => format!("t{} {who} walks {k}", turn.sn),
    };
    let losses = |its: bool| {
        let all = mark.hurt.iter().filter(|h| (h.2 == turn.who) == its);
        all.map(|&(f, dmg, _)| format!("{} -{dmg}", fighter_label(m, f)))
            .collect::<Vec<_>>()
    };
    let its = losses(true);
    match turn.play {
        Play::Move(slot) => {
            line.push_str(&format!(
                ", plays {} {}",
                slot_word(slot),
                mark.name.unwrap_or_default()
            ));
            if !its.is_empty() {
                line.push_str(&format!(": {}", its.join(", ")));
            }
        }
        Play::Spoilt(slot) => {
            let name = mark.name.unwrap_or_default();
            line.push_str(&format!(", tries {} {name}", slot_word(slot)));
        }
        Play::Taken => line.push_str(", led by something else"),
        Play::Walk | Play::Missed => {}
    }
    // (what stays of an earlier move of its own hits even when it plays none)
    if !matches!(turn.play, Play::Move(_)) && !its.is_empty() {
        line.push_str(&format!("; {}", its.join(", ")));
    }
    let healed = mark
        .healed
        .iter()
        .map(|&(f, hp)| format!("{} +{hp}", fighter_label(m, f)));
    let outs = mark.outs.iter().map(|&f| format!("{} is out", fighter_label(m, f)));
    for more in losses(false).into_iter().chain(healed).chain(outs) {
        line.push_str("; ");
        line.push_str(&more);
    }
    line
}

/// Every turn of the match as [`turn_line`] says it, in order.
pub fn turn_lines(m: &Match) -> Vec<String> {
    let marks = marks(m);
    m.turns
        .iter()
        .zip(&marks)
        .map(|(t, mark)| turn_line(m, t, mark))
        .collect()
}

/// The turn strip as text, from the story's turn marks, one word a mark: the side's letter, then `2`, `3` or `L` for a
/// special (LV2, LV3, LOW), `.` for an ability that hurt somebody, `-` for a turn that didn't and `m` for a missed one,
/// then an `x` for each fighter that went out on it.
pub fn strip(marks: &[TurnMark]) -> String {
    let words: Vec<String> = marks
        .iter()
        .map(|t| {
            let mark = match &t.special {
                _ if t.lost => "m",
                Some((2, _)) => "2",
                Some((3, _)) => "3",
                Some(_) => "L",
                None if t.damage > 0.0 => ".",
                None => "-",
            };
            format!("{}{mark}{}", letter(t.side.into()), "x".repeat(t.pops.into()))
        })
        .collect();
    words.join(" ")
}

/// What the strip's marks mean.
pub const STRIP_KEY: &str = "(a turn is its side, then . a hit, 2 3 or L a special, - nobody hurt, m a missed turn; x \
                             a fighter knocked out)";

/// The outcome in words: "A (FLUTE x3) wins by K.O. at 50.67 s with 23.4 % of its health left", or nobody wins.
pub fn outcome(c: &Candidate, sides: &[Vec<String>]) -> String {
    match (c.story.winner, c.story.t_ko) {
        (Some(w), Some(t)) => format!(
            "{} wins by K.O. at {} with {:.1} % of its health left",
            side_named(sides, w),
            secs(t),
            c.story.winner_hp
        ),
        _ => "nobody wins before the video ends".to_string(),
    }
}

/// A match and its verdict in lines of text: who fought, the outcome, its tags, the lead, the longest wait for a hit,
/// the specials played first, the LOWs, the verdict and the turn strip.
pub fn story_lines(c: &Candidate, m: &Match, ff: &FightFile) -> Vec<String> {
    let sides = &ff.dive.sides;
    let st = &c.story;
    let or_none = |all: Vec<String>, by: &str| {
        if all.is_empty() {
            "none".to_string()
        } else {
            all.join(by)
        }
    };
    let all: Vec<String> = (0..sides.len()).map(|s| side_named(sides, s)).collect();
    let tags = tags(m).iter().map(|t| t.words().to_string()).collect();
    let leads = if st.lc_t.is_empty() {
        String::new()
    } else {
        let times: Vec<String> = st.lc_t.iter().map(|t| secs(*t)).collect();
        format!(" (at {})", times.join(", "))
    };
    let first = |(t, side, name): &(f64, usize, String)| format!("{} {} {name}", secs(*t), letter(*side));
    let v = &c.verdict;
    vec![
        format!("{}, {}, seed {}", all.join(" against "), kind_words(ff), st.seed),
        outcome(c, sides),
        format!("tags: {}", or_none(tags, ", ")),
        format!("lead changes: {}{leads}", st.lead_changes),
        format!("longest time without a hit: {}", secs(st.max_gap)),
        format!(
            "first specials: {}",
            or_none(st.firsts.iter().map(first).collect(), "; ")
        ),
        format!("LOWs played: {}", or_none(st.lows.clone(), ", ")),
        if v.fits {
            format!("fits the series: yes, story score {:.2}", v.score)
        } else {
            let why = v.misses.join("; ");
            format!("fits the series: no ({why}), story score {:.2}", v.score)
        },
        format!("turn strip: {}", strip(&st.turns)),
        STRIP_KEY.to_string(),
    ]
}

/// A judged match as a JSON object; with the match its tags, turn strip and turns too.
pub fn story_json(c: &Candidate, m: Option<&Match>, ff: &FightFile) -> Value {
    let st = &c.story;
    let firsts: Vec<Value> = st
        .firsts
        .iter()
        .map(|(t, side, name)| json!({"t": num(*t), "side": *side, "special": name}))
        .collect();
    let mut v = json!({
        "seed": st.seed,
        "game": Game::StageDive.word(),
        "kind": ff.dive.kind,
        "stage": ff.dive.stage,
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
        let marks = marks(m);
        let turns = m.turns.iter().zip(&marks).map(|(t, mark)| turn_json(m, t, mark));
        let tags: Vec<&str> = tags(m).iter().map(|t| t.words()).collect();
        obj.insert("tags".into(), json!(tags));
        obj.insert("strip".into(), json!(strip(&st.turns)));
        obj.insert("turns".into(), turns.collect());
    }
    v
}

/// One turn for the story's JSON: whose it was, what it played, whom it hurt and who went out.
fn turn_json(m: &Match, turn: &Turn, mark: &Mark) -> Value {
    let play = match turn.play {
        Play::Move(slot) => slot_word(slot),
        Play::Walk => "walk",
        Play::Missed => "missed",
        Play::Spoilt(_) => "spoilt",
        Play::Taken => "taken",
    };
    let hurt = mark
        .hurt
        .iter()
        .map(|&(who, dmg, by)| json!({"who": who, "dmg": dmg, "by": by}));
    let healed = mark.healed.iter().map(|&(who, hp)| json!({"who": who, "hp": hp}));
    json!({
        "n": turn.sn,
        "side": turn.side,
        "t_start": num(mark.from),
        "t_hit": num(mark.t),
        "who": turn.who,
        "name": fighter_label(m, turn.who),
        "steps": turn.steps,
        "play": play,
        "move": mark.name,
        "hurt": hurt.collect::<Vec<_>>(),
        "healed": healed.collect::<Vec<_>>(),
        "outs": mark.outs,
        "line": turn_line(m, turn, mark),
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

    fn names(all: &[&str]) -> Vec<String> {
        all.iter().map(|n| n.to_string()).collect()
    }

    #[test]
    fn sides_read_plainly() {
        assert_eq!(side_words(&names(&["FLUTE"])), "FLUTE");
        assert_eq!(side_words(&names(&["FLUTE", "FLUTE", "FLUTE"])), "FLUTE x3");
        assert_eq!(side_words(&names(&["FLUTE", "CLARINET"])), "FLUTE and CLARINET");
        assert_eq!(side_words(&names(&["FLUTE", "TUBA", "HARP"])), "FLUTE, TUBA and HARP");
        let sides = vec![names(&["FLUTE", "FLUTE"]), names(&["TUBA", "TUBA"])];
        assert_eq!(side_named(&sides, 1), "B (TUBA x2)");
        assert_eq!(letter(0), 'A');
        assert_eq!(letter(5), 'F');
    }

    #[test]
    fn a_match_reads_turn_by_turn() {
        let file = include_str!("../../../../fights/dive/pairs.toml");
        let ff = FightFile::parse(file).expect("the sample");
        let m = play(&ff, Path::new("pairs.toml"), ff.seed.expect("its seed")).expect("a match");
        let lines = turn_lines(&m);
        assert_eq!(lines.len(), m.turns.len());
        assert!(lines[0].starts_with("t1 "), "{lines:#?}");
        // Every knock-out and every move that hurt somebody is in its turn's line.
        assert_eq!(
            lines.iter().map(|l| l.matches(" is out").count()).sum::<usize>(),
            m.outs.len()
        );
        for (t, line) in m.turns.iter().zip(&lines) {
            match t.play {
                Play::Move(slot) => assert!(line.contains(&format!(", plays {} ", slot_word(slot))), "{line}"),
                Play::Missed => assert!(line.contains(" misses its turn"), "{line}"),
                Play::Spoilt(slot) => assert!(line.contains(&format!(", tries {} ", slot_word(slot))), "{line}"),
                Play::Taken => assert!(line.contains(", led by something else"), "{line}"),
                Play::Walk => assert!(!line.contains("plays"), "{line}"),
            }
        }
        let c = bf_story::stage_dive::judge(&m, &bf_story::stage_dive::Sheet::new());
        let words = strip(&c.story.turns);
        assert_eq!(words.split(' ').count(), m.turns.len());
        assert_eq!(words.matches('x').count(), m.outs.len());
    }
}
