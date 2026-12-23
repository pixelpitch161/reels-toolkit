//! `ballfight sim <fight.toml> [--seed N] --out <file>`: fight one seed and save it.
//!
//! A boxing fight is saved as its recording (`.bfrec`). A Bar Fight (`game = "bar_fight"`) is saved as its match, the
//! whole record as JSON (`.json`), and `sim` prints a line a turn: the turn, the shooter (its side and its place
//! among its side's balls, from 1), its fighter, what it played and what that did to each ball (`t13 A2 TRUMPET
//! FANFARE -> B1 -212 pop`), then how the match ended, naming the K.O. turn as the fight cards do (the turn whose
//! shot made the K.O.). `--json` gives the match's own `ko_turn` and `t_ko`, as its record has them.
//!
//! A Stage Dive file (`game = "stage_dive"`) plays the seed's match instead, prints one line a turn ("t13 A1 FLUTE
//! walks 2, plays LV2 FLUTTER TONGUE: B2 EUPHONIUM -120; B2 EUPHONIUM is out") and the outcome, and `--out` writes the
//! match as JSON.

use std::path::{Path, PathBuf};

use bf_barfight::kit::kit;
use bf_barfight::world::StatusKind;
use bf_barfight::{Match, Play, Side, Turn};
use bf_core::fightfile::{FightFile, Game};
use serde_json::json;

use crate::cmd::dive;
use crate::{
    Ctx, Done, json_text, load_game, match_hash, match_json, new_file, say, say_json, secs, seed_of, stopped,
    write_new, write_new_with,
};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N")]
    seed: Option<u64>,
    /// The file to write (a new file): a boxing fight's recording (.bfrec), a Bar Fight's or a Stage Dive's match
    /// (.json).
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let ff = load_game(&a.fight)?;
    match ff.game {
        Game::Boxing => boxing(a, ctx, &ff),
        Game::BarFight => bar_fight(a, ctx, &ff),
        Game::StageDive => stage_dive(a, ctx, &ff),
    }
}

/// `sim` of a boxing fight: its recording.
fn boxing(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let seed = seed_of(ff, &a.fight, a.seed)?;
    new_file(&a.out)?;
    let rec = crate::fight(ff, &a.fight, seed, true)?;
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

/// `sim` of a Bar Fight: a line a turn, and the match as JSON.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let seed = seed_of(ff, &a.fight, a.seed)?;
    new_file(&a.out)?;
    let m = crate::bar_match(ff, &a.fight, seed, true)?;
    stopped(ctx, "the match")?;
    let bytes = match_json(&m)?;
    write_new(&a.out, &bytes)?;
    let hash = match_hash(&bytes);
    let winner = m.winner.map(|w| m.names[w.index()].as_str());
    if ctx.json {
        say_json(&json!({
            "game": Game::BarFight.word(),
            "seed": seed,
            "winner": m.winner.map(Side::index),
            "winner_name": winner,
            "ko_turn": m.ko_turn,
            "t_ko": m.t_ko,
            "turns": m.turns.len(),
            "hash": hash,
            "out": a.out.display().to_string(),
        }));
        return Ok(());
    }
    for turn in &m.turns {
        say(&turn_line(&m, turn));
    }
    say(&format!(
        "seed {seed}: {}, {} turns, hash {hash}; saved {}",
        outcome(&m),
        m.turns.len(),
        a.out.display()
    ));
    Ok(())
}

/// `sim` of a Stage Dive: a line a turn, the outcome, and the match as JSON in `--out`.
fn stage_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let seed = seed_of(ff, &a.fight, a.seed)?;
    new_file(&a.out)?;
    let m = dive::play(ff, &a.fight, seed)?;
    stopped(ctx, "the match")?;
    let value = dive::match_json(&m)?;
    write_new(&a.out, format!("{}\n", json_text(&value)).as_bytes())?;
    let sides = &ff.dive.sides;
    if ctx.json {
        say_json(&json!({
            "game": Game::StageDive.word(),
            "seed": seed,
            "kind": m.kind.word(),
            "winner": m.winner,
            "winner_side": m.winner.map(|w| dive::letter(usize::from(w)).to_string()),
            "t_ko": m.t_ko(),
            "turns": m.turns.len(),
            "hash": dive::match_hash(&m)?,
            "out": a.out.display().to_string(),
        }));
    } else {
        for line in dive::turn_lines(&m) {
            say(&line);
        }
        let outcome = match (m.winner, m.t_ko()) {
            (Some(w), Some(t)) => format!(
                "{} wins by K.O. at {}",
                dive::side_named(sides, usize::from(w)),
                secs(t)
            ),
            _ => "nobody wins before the video ends".to_string(),
        };
        say(&format!(
            "seed {seed}: {outcome}, {} turns; saved {}",
            m.turns.len(),
            a.out.display()
        ));
    }
    Ok(())
}

/// How the match `m` ended, in words, its K.O. turn named as the fight cards name it ([`crate::ko_turn`]): damage left
/// on a ball that goes off at the next turn's aim and makes the K.O. there is the turn's that left it, and the line
/// says where it went off.
fn outcome(m: &Match) -> String {
    let winner = m.winner.map(|w| m.names[w.index()].as_str());
    let named = crate::ko_turn(&bf_story::bar_story(m)).or(m.ko_turn);
    match (winner, named, m.ko_turn, m.t_ko) {
        (Some(w), Some(n), Some(k), Some(t)) if m.turns.iter().any(|turn| turn.n == k && turn.play == Play::Over) => {
            format!(
                "{w} wins by K.O. in turn {n}, the damage it left popping the last ball at turn {k}'s aim ({})",
                secs(t)
            )
        }
        (Some(w), Some(n), _, Some(t)) => format!("{w} wins by K.O. in turn {n}, the last ball popping at {}", secs(t)),
        _ => "no K.O.: the turns run out".to_string(),
    }
}

/// A ball as the lines name it: its side and its place among its side's balls, from 1 (`B1`).
fn ball_name(m: &Match, ball: usize) -> String {
    m.balls.get(ball).map_or_else(
        || format!("ball {ball}"),
        |b| format!("{}{}", side_letter(b.side), b.idx + 1),
    )
}

/// `A` or `B`.
fn side_letter(side: Side) -> char {
    match side {
        Side::A => 'A',
        Side::B => 'B',
    }
}

/// What one turn's hits and statuses did to one ball.
#[derive(Default)]
struct Effect {
    /// The HP its hits took off.
    damage: f64,
    /// Whether a dome took one of them whole.
    blocked: bool,
    popped: bool,
    frozen: bool,
    weakened: bool,
    /// Whether a dome went over it.
    domed: bool,
    /// The HP it got back.
    healed: f64,
    /// Whether damage was left on it to go off later.
    pending: bool,
}

impl Effect {
    /// The effect's words after its ball's name (`-212 pop`).
    fn words(&self) -> Vec<String> {
        let mut words = Vec::new();
        if self.damage > 0.0 {
            words.push(format!("-{:.0}", self.damage));
        }
        let flags = [
            (self.blocked, "blocked"),
            (self.popped, "pop"),
            (self.frozen, "frozen"),
            (self.weakened, "weakened"),
            (self.domed, "domed"),
        ];
        words.extend(flags.iter().filter(|(on, _)| *on).map(|(_, w)| (*w).to_string()));
        if self.healed > 0.0 {
            words.push(format!("+{:.0}", self.healed));
        }
        if self.pending {
            words.push("pending".to_string());
        }
        words
    }
}

/// The line of turn `turn` of the match `m`: `t<n> <shooter> <fighter> <what it played> -> <effects>`, each effect a
/// ball and what the turn did to it (`B1 -212 pop`), in the order they came. Damage left by an earlier turn that goes
/// off at this turn's aim names that turn (`B2 -30 (t8)`); a shot that hit no ball says whether it touched cover; the
/// turn of the K.O. ends with `, K.O.`. A side that lost its turn, or whose turn never came (the damage left went
/// off at its aim and ended the match), is named by its side alone.
fn turn_line(m: &Match, turn: &Turn) -> String {
    let side = turn.side.index();
    let fighter = m.names[side].as_str();
    let who = turn
        .ball
        .map_or_else(|| side_letter(turn.side).to_string(), |b| ball_name(m, b));
    let attack = kit(fighter).map_or("its attack", |k| k.attack.name);
    let played = match &turn.play {
        Play::Shot => attack.to_string(),
        Play::Special { name, .. } => name.clone(),
        Play::Open => format!("{attack}, opening a way"),
        Play::Lost => "loses the turn (its balls were frozen)".to_string(),
        Play::Over => "never shoots: the damage left goes off".to_string(),
    };
    // each ball's effect from each turn (the turn the damage was left in, or this one), in the order they came
    let mut effects: Vec<((usize, u32), Effect)> = Vec::new();
    for h in &turn.hits {
        let e = effect_at(&mut effects, (h.ball, h.from_turn));
        e.damage += h.damage;
        e.blocked |= h.shielded;
        e.popped |= h.popped;
    }
    for s in &turn.status {
        let key = (s.ball, turn.n);
        match s.what {
            StatusKind::Frozen => effect_at(&mut effects, key).frozen = true,
            StatusKind::Weakened => effect_at(&mut effects, key).weakened = true,
            StatusKind::Shield => effect_at(&mut effects, key).domed = true,
            StatusKind::Healed(hp) | StatusKind::Returned(hp) => effect_at(&mut effects, key).healed += hp,
            StatusKind::Pending => effect_at(&mut effects, key).pending = true,
            // a thaw, a weakness spent, a dome's end and a shell breaking say nothing that the turn's words and its hits
            // do not
            StatusKind::Thawed
            | StatusKind::Recovered
            | StatusKind::ShieldBroken
            | StatusKind::ShieldGone
            | StatusKind::Shell => {}
        }
    }
    let shown: Vec<String> = effects
        .iter()
        .map(|((ball, from), e)| {
            let mut words = vec![ball_name(m, *ball)];
            words.extend(e.words());
            if *from != turn.n {
                words.push(format!("(t{from})"));
            }
            words.join(" ")
        })
        .collect();
    let mut line = format!("t{} {who} {fighter} {played}", turn.n);
    if !shown.is_empty() {
        line.push_str(&format!(" -> {}", shown.join(", ")));
    } else if turn.ball.is_some() {
        let touched = turn.traces.iter().any(|tr| !tr.contacts.is_empty());
        line.push_str(if touched { " -> cover" } else { " -> nothing" });
    }
    if m.ko_turn == Some(turn.n) {
        line.push_str(", K.O.");
    }
    line
}

/// The effect of `key` (a ball and the turn it came from) in `effects`, added at the end where it is new.
fn effect_at(effects: &mut Vec<((usize, u32), Effect)>, key: (usize, u32)) -> &mut Effect {
    let k = match effects.iter().position(|(at, _)| *at == key) {
        Some(k) => k,
        None => {
            effects.push((key, Effect::default()));
            effects.len() - 1
        }
    };
    &mut effects[k].1
}

#[cfg(test)]
mod tests {
    use bf_barfight::kit::{Form, Level};
    use bf_barfight::shot::Trace;
    use bf_barfight::{Hit, Status};

    use super::*;

    /// The sample Bar Fight's match of seed 7: three TRUMPETs (A1 to A3, balls 0 to 2) against three TUBAs (B1 to B3,
    /// balls 3 to 5), with no K.O.
    fn sample() -> Match {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights/bar/trumpet_vs_tuba.toml");
        let ff = crate::load_fight(&path).expect("the sample loads");
        let mut m = crate::bar_match(&ff, &path, 7, true).expect("the sample is fought");
        m.ko_turn = None;
        m
    }

    /// Turn `n` of `side`, shot by `ball` playing `play`, with no hits, statuses or traces (the rest is `m`'s first).
    fn turn(m: &Match, n: u32, side: Side, ball: Option<usize>, play: Play) -> Turn {
        Turn {
            n,
            side,
            ball,
            play,
            hits: Vec::new(),
            status: Vec::new(),
            traces: Vec::new(),
            ..m.turns[0].clone()
        }
    }

    /// A hit on `ball` from the shot of turn `from_turn`.
    fn hit(ball: usize, from_turn: u32, damage: f64, popped: bool) -> Hit {
        Hit {
            t: 30.0,
            ball,
            from_turn,
            damage,
            popped,
            ..Hit::default()
        }
    }

    fn status(ball: usize, what: StatusKind) -> Status {
        Status { t: 30.0, ball, what }
    }

    fn special(name: &str) -> Play {
        Play::Special {
            level: Level::Lv2,
            name: name.to_string(),
            form: Form::BigRing,
        }
    }

    /// The normal attack of `fighter`'s kit.
    fn attack(fighter: &str) -> &'static str {
        kit(fighter).expect("a kit").attack.name
    }

    /// A shot's line: what it did to each ball, the hits on one ball from one turn added up, damage left by an earlier
    /// turn going off first and naming that turn, a dome taking a hit whole.
    #[test]
    fn a_turn_line_says_what_the_shot_did_to_each_ball() {
        let m = sample();
        let mut t = turn(&m, 13, Side::A, Some(1), special("FANFARE"));
        t.hits = vec![hit(3, 13, 212.0, true)];
        assert_eq!(turn_line(&m, &t), "t13 A2 TRUMPET FANFARE -> B1 -212 pop");
        let mut t = turn(&m, 6, Side::B, Some(4), Play::Shot);
        t.hits = vec![
            hit(3, 5, 30.0, false),
            hit(2, 6, 40.0, false),
            hit(1, 6, 0.0, false),
            hit(2, 6, 25.25, false),
        ];
        t.hits[2].shielded = true;
        assert_eq!(
            turn_line(&m, &t),
            format!("t6 B2 TUBA {} -> B1 -30 (t5), A3 -65, A2 blocked", attack("TUBA"))
        );
    }

    /// What a turn did besides damage, on each ball in the order it came; a thaw, a weakness spent and a dome breaking
    /// say nothing.
    #[test]
    fn a_turn_line_says_what_else_happened_to_each_ball() {
        let m = sample();
        let mut t = turn(&m, 8, Side::B, Some(3), special("SUBSONIC"));
        t.hits = vec![hit(0, 8, 50.0, false)];
        t.status = vec![
            status(0, StatusKind::Frozen),
            status(5, StatusKind::Thawed),
            status(1, StatusKind::Weakened),
            status(3, StatusKind::Shield),
            status(4, StatusKind::Healed(35.0)),
            status(2, StatusKind::Pending),
            status(1, StatusKind::Recovered),
            status(3, StatusKind::ShieldBroken),
        ];
        assert_eq!(
            turn_line(&m, &t),
            "t8 B1 TUBA SUBSONIC -> A1 -50 frozen, A2 weakened, B1 domed, B2 +35, A3 pending"
        );
    }

    /// A shot that hit no ball says whether it touched cover; a side that lost its turn, or whose turn never came, is
    /// named by its side alone; the K.O.'s turn says so.
    #[test]
    fn a_turn_line_with_no_hit() {
        let mut m = sample();
        let trace = m.turns.iter().flat_map(|t| &t.traces).next().cloned().expect("a trace");
        let mut t = turn(&m, 2, Side::B, Some(5), Play::Open);
        t.traces = vec![Trace {
            contacts: vec![(0.5, 0)],
            ..trace
        }];
        let open = format!("t2 B3 TUBA {}, opening a way -> cover", attack("TUBA"));
        assert_eq!(turn_line(&m, &t), open);
        t.play = Play::Shot;
        t.traces[0].contacts.clear();
        assert_eq!(turn_line(&m, &t), format!("t2 B3 TUBA {} -> nothing", attack("TUBA")));
        let t = turn(&m, 4, Side::A, None, Play::Lost);
        assert_eq!(turn_line(&m, &t), "t4 A TRUMPET loses the turn (its balls were frozen)");
        let mut t = turn(&m, 9, Side::B, None, Play::Over);
        t.hits = vec![hit(3, 8, 44.0, true)];
        m.ko_turn = Some(9);
        assert_eq!(
            turn_line(&m, &t),
            "t9 B TUBA never shoots: the damage left goes off -> B1 -44 pop (t8), K.O."
        );
    }

    /// How a match ended names its K.O. turn as the fight cards do: the turn whose shot made the K.O. Damage left on a
    /// ball that goes off at the next turn's aim and makes the K.O. there is the turn's that left it, and the line
    /// says where it went off (final review A, Minor 1).
    #[test]
    fn the_outcome_names_the_ko_turn_as_the_cards_do() {
        use crate::bar_matches::{cornet, first, sample, went_off};
        let told = |m: &Match| {
            let winner = m.names[m.winner.expect("a winner").index()].clone();
            (winner, m.ko_turn.expect("a K.O."), m.t_ko.expect("a K.O."))
        };
        let m = first(cornet, went_off);
        let (winner, n, _) = told(&m);
        assert_eq!(
            outcome(&m),
            format!(
                "{winner} wins by K.O. in turn {}, the damage it left popping the last ball at turn {n}'s aim ({})",
                n - 1,
                secs(m.clock.t_aim(n))
            )
        );
        let m = first(sample, |m| m.winner.is_some() && !went_off(m));
        let (winner, n, t) = told(&m);
        let pops = format!(
            "{winner} wins by K.O. in turn {n}, the last ball popping at {}",
            secs(t)
        );
        assert_eq!(outcome(&m), pops);
        let m = first(sample, |m| m.winner.is_none());
        assert_eq!(outcome(&m), "no K.O.: the turns run out");
    }
}
