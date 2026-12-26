//! `ballfight sound <fight.toml> --out audio.wav [--stems DIR] [--seed N | --rec F] [--arrangement A]
//! [--music-seed N] [--melody-style S] [--played FILE]`: build the soundtrack and save
//! the master as a 16-bit stereo .wav (48 kHz, 2,928,640 frames, as the video holds it); `--stems` also saves each
//! bus as `<bus>.wav` in that folder (made if missing; it must be empty); `--played` saves the ordinary notes each
//! fighter sounded under the Composed arrangement, as JSON (`{"FLUTE": [[seconds, note], ...], ...}`).
//!
//! A Bar Fight file (`game = "bar_fight"`) fights the match of the seed (`--seed`, else the file's), scores it as
//! `bf_content::build_bar_soundtrack` does (always the theme's Composed band, so `--arrangement` changes nothing
//! there) and reports its K.O. and its levels. The K.O.: the turn the fight cards name, when it counts (as the story
//! and the render's K.O.-window check count it) and when its last pop landed, and whether it counts in the K.O.
//! window. The levels: the loudness, how far each side stands over the band in its groove, the loop join as the render's
//! loop check hears it, and how the blows stand out ([`bf_content::bar_heard`]). `--rec` and `--played` are boxing's and
//! are refused for a Bar Fight.
//!
//! A Stage Dive file (`game = "stage_dive"`) is the same: the match of the seed, scored as
//! `bf_content::build_dive_soundtrack` does, and its K.O. and levels report, its K.O. counting when the last knock-out
//! lands and every instrument of the line-up over the band.

use std::path::{Path, PathBuf};

use bf_barfight::Match;
use bf_barfight::time::KO_WINDOW;
use bf_content::{BarHeard, TurnHeard};
use bf_core::fightfile::{FightFile, Game};
use bf_export::checks::as_wav16;
use bf_export::checks::loopcheck::loop_audio;
use bf_sound::master::Soundtrack;
use bf_sound::polish::{OVER_BAND, loud};
use bf_sound::wav::wav16_bytes;
use serde_json::{Value, json};

use crate::cmd::dive;
use crate::{
    Ctx, Done, Fail, load_fight, need_ko, new_file, note, say, say_json, seed_of, stopped, the_fight, write_new,
};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The .wav to write (a new file).
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
    /// Also save each bus as a .wav in this folder (made if missing; it must be empty).
    #[arg(long, value_name = "DIR")]
    stems: Option<PathBuf>,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N", conflicts_with = "rec")]
    seed: Option<u64>,
    /// Read this recording instead of fighting the seed (Boxing only).
    #[arg(long, value_name = "FILE")]
    rec: Option<PathBuf>,
    /// The arrangement to play: classic or composed (default: the fight file's).
    #[arg(long, value_name = "NAME", value_parser = crate::arrangement)]
    arrangement: Option<String>,
    /// The composer's seed (default: the fight file's music seed).
    #[arg(long, value_name = "N")]
    music_seed: Option<u64>,
    /// The melody style of the Composed arrangement: signature, climbing, riff, runs, broken_chords or anchor,
    /// or auto for the pick the theme and the music seed give (default: the fight file's).
    #[arg(long, value_name = "NAME", value_parser = melody_style)]
    melody_style: Option<String>,
    /// The Band slider of the Composed arrangement: how much louder than the default the band plays against the
    /// fighters, in dB, from -6 to 6 (default: the fight file's).
    #[arg(long, value_name = "DB", allow_negative_numbers = true, value_parser = band_level)]
    band_level: Option<f64>,
    /// Also save the notes each fighter sounded, as JSON (a new file; boxing only).
    #[arg(long, value_name = "FILE")]
    played: Option<PathBuf>,
}

/// `--melody-style auto`: the style the theme's list and the music seed pick.
const AUTO: &str = "auto";

/// `--melody-style <name>`.
fn melody_style(text: &str) -> Result<String, String> {
    use bf_sound::music::Style;
    let t = text.trim();
    if t == AUTO || Style::from_key(t).is_some() {
        Ok(t.to_string())
    } else {
        let all: Vec<&str> = Style::ALL.iter().map(|s| s.key()).collect();
        Err(format!(
            "{text} is not a melody style; give {AUTO} or one of {}",
            all.join(", ")
        ))
    }
}

/// `--band-level <dB>`.
fn band_level(text: &str) -> Result<f64, String> {
    use bf_core::fightfile::BAND_LEVEL;
    match text.trim().parse::<f64>() {
        Ok(v) if (-BAND_LEVEL..=BAND_LEVEL).contains(&v) => Ok(v),
        _ => Err(format!(
            "{text} is not a band level; give a number of dB from -{BAND_LEVEL} to {BAND_LEVEL}"
        )),
    }
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let mut ff = load_fight(&a.fight)?;
    crate::music_flags(&mut ff, &a.fight, a.arrangement.as_ref(), a.music_seed)?;
    if let Some(style) = &a.melody_style {
        ff.music.melody_style = Some(if style == AUTO {
            bf_content::composer::pick_style(&ff.music.theme, ff.music.music_seed)
                .key()
                .to_string()
        } else {
            style.clone()
        });
    }
    if let Some(level) = a.band_level {
        ff.music.band_level = Some(level);
    }
    if ff.game == Game::BarFight {
        return bar_fight(a, ctx, &ff);
    }
    if ff.game == Game::StageDive {
        return stage_dive(a, ctx, &ff);
    }
    new_file(&a.out)?;
    if let Some(path) = &a.played {
        new_file(path)?;
    }
    if let Some(dir) = &a.stems {
        empty_folder(dir)?;
    }
    let rec = the_fight(&ff, &a.fight, a.rec.as_deref(), a.seed, true)?;
    need_ko(&rec)?;
    stopped(ctx, "the soundtrack")?;
    note("sound: building the soundtrack");
    let (st, played) =
        bf_content::build_soundtrack_played(&rec, &ff).map_err(|e| Fail(format!("{}: {e}.", a.fight.display())))?;
    stopped(ctx, "the soundtrack")?;
    write_new(&a.out, &wav16_bytes(&st.master))?;
    if let Some(path) = &a.played {
        write_new(path, json!(played).to_string().as_bytes())?;
    }
    let stems = save_stems(a.stems.as_deref(), &st)?;
    if ctx.json {
        say_json(&json!({
            "seed": rec.seed,
            "frames": st.master.len(),
            "out": a.out.display().to_string(),
            "stems": stems,
        }));
    } else {
        say(&format!("soundtrack of seed {}: saved {}", rec.seed, a.out.display()));
        for s in &stems {
            say(&format!("saved {s}"));
        }
    }
    Ok(())
}

/// `ballfight sound` of a Bar Fight file: the match of the seed, its soundtrack (and stems) and its levels report.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let file = a.fight.display();
    if a.rec.is_some() {
        return Err(crate::bar_rec_refused(&a.fight));
    }
    if a.played.is_some() {
        return Err(Fail(format!(
            "{file} is a Bar Fight, and --played saves the notes of a boxing fight's Composed parts; leave it out."
        )));
    }
    new_file(&a.out)?;
    if let Some(dir) = &a.stems {
        empty_folder(dir)?;
    }
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = bf_content::bar_match(ff, seed).map_err(|e| Fail(format!("{file}: {e}.")))?;
    let Some((ko_line, ko_json)) = ko_report(&m) else {
        return Err(Fail(format!(
            "seed {seed} has no K.O., so it has no video; choose another seed."
        )));
    };
    stopped(ctx, "the soundtrack")?;
    note("sound: building the Bar Fight soundtrack");
    let st = bf_content::build_bar_soundtrack(&m, ff).map_err(|e| Fail(format!("{file}: {e}.")))?;
    stopped(ctx, "the soundtrack")?;
    write_new(&a.out, &wav16_bytes(&st.master))?;
    let stems = save_stems(a.stems.as_deref(), &st)?;
    let heard = bf_content::bar_heard(&m, ff, &st).map_err(|e| Fail(format!("{file}: {e}.")))?;
    // the loop join as the render's loop check hears it: the master as its 16-bit file holds it
    let join = loop_audio(&as_wav16(&st.master));
    let number = |key: &str| join.numbers.get(key).copied().unwrap_or(f64::NAN);
    if ctx.json {
        let mut v = json!({
            "game": Game::BarFight.word(),
            "seed": seed,
            "frames": st.master.len(),
            "out": a.out.display().to_string(),
            "stems": stems,
            "lufs": heard.lufs,
            "over_band": heard.over_band,
            "blows": heard.turns.iter().map(|t| json!({
                "turn": t.n,
                "special": t.special,
                "breath": t.breath,
                "blow": t.blow,
                "lead": t.lead,
            })).collect::<Vec<_>>(),
            "ko_over": heard.ko_over,
            "longest_silence": heard.silence,
            "rise": heard.rise,
            "loop_join": {
                "smooth": join.pass,
                "step_db": number("step_db"),
                "jump": number("jump"),
            },
        });
        if let (Some(v), Value::Object(ko)) = (v.as_object_mut(), ko_json) {
            v.extend(ko);
        }
        say_json(&v);
        return Ok(());
    }
    say(&format!(
        "Bar Fight soundtrack of seed {seed}: saved {}",
        a.out.display()
    ));
    for s in &stems {
        say(&format!("saved {s}"));
    }
    say(&ko_line);
    let over: Vec<String> = (0..2)
        .map(|k| match heard.over_band[k] {
            Some(db) => format!("{} {db:.1} dB", m.names[k]),
            None => format!("{} never heard", m.names[k]),
        })
        .collect();
    say(&format!(
        "levels: {:.1} LUFS (the aim {:.0}); over the band {} (the aim {OVER_BAND:.0} dB); the loop join {:.1} dB \
         apart, jump {:.3}: {}",
        heard.lufs,
        loud::TARGET,
        over.join(", "),
        number("step_db"),
        number("jump"),
        if join.pass { "smooth" } else { "not smooth" }
    ));
    say(&blows_line(&heard));
    Ok(())
}

/// How the blows of a finished Bar Fight stand out, in one line: how far they step out of the breath before them, how
/// far the shooter leads them, and the K.O. against every other moment.
fn blows_line(heard: &BarHeard) -> String {
    let steps = |special: bool| -> String {
        let steps: Vec<f64> = heard
            .turns
            .iter()
            .filter(|t| t.special == special && !t.ko && !t.through)
            .map(TurnHeard::step)
            .collect();
        match steps.iter().copied().reduce(f64::min) {
            Some(least) => format!(
                "{:.1} dB (the least {least:.1})",
                steps.iter().sum::<f64>() / steps.len() as f64
            ),
            None => "none".to_string(),
        }
    };
    let leads: Vec<f64> = heard.turns.iter().filter_map(|t| t.lead).collect();
    let lead = match leads.iter().copied().reduce(f64::min) {
        Some(least) => format!(
            "the shooter leads by {:.1} dB (the least {least:.1})",
            leads.iter().sum::<f64>() / leads.len() as f64
        ),
        None => "no shooter is heard".to_string(),
    };
    format!(
        "blows: a shot steps {} out of its breath, a special {}; {lead}; the K.O. is {:+.1} dB over every other moment; \
         the longest silence {:.2} s",
        steps(false),
        steps(true),
        heard.ko_over,
        heard.silence
    )
}

/// `ballfight sound` of a Stage Dive file: the match of the seed, its soundtrack (and stems) and its levels report.
fn stage_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let file = a.fight.display();
    if a.rec.is_some() {
        return Err(Fail(format!(
            "{file} is a Stage Dive, which is fought from its seed, and --rec reads a boxing recording; give --seed \
             N or leave both out for the fight file's seed."
        )));
    }
    if a.played.is_some() {
        return Err(Fail(format!(
            "{file} is a Stage Dive, and --played saves the notes of a boxing fight's Composed parts; leave it out."
        )));
    }
    new_file(&a.out)?;
    if let Some(dir) = &a.stems {
        empty_folder(dir)?;
    }
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = bf_content::dive_match(ff, seed).map_err(|e| Fail(format!("{file}: {e}.")))?;
    let t_ko = dive::won(&m)?;
    let ko_turn = m.ko().map_or(0, |o| o.sn);
    stopped(ctx, "the soundtrack")?;
    note("sound: building the Stage Dive soundtrack");
    let st = bf_content::build_dive_soundtrack(&m, ff).map_err(|e| Fail(format!("{file}: {e}.")))?;
    stopped(ctx, "the soundtrack")?;
    write_new(&a.out, &wav16_bytes(&st.master))?;
    let stems = save_stems(a.stems.as_deref(), &st)?;
    let levels = bf_content::dive_levels(&m, ff, &st).map_err(|e| Fail(format!("{file}: {e}.")))?;
    let join = loop_audio(&as_wav16(&st.master));
    let number = |key: &str| join.numbers.get(key).copied().unwrap_or(f64::NAN);
    // a Stage Dive is judged by when its last knock-out lands, not by its turn
    let window = bf_dive::clock::KO_WINDOW;
    if ctx.json {
        let over: serde_json::Map<String, serde_json::Value> = levels
            .over_band
            .iter()
            .map(|(name, db)| (name.clone(), json!(db)))
            .collect();
        say_json(&json!({
            "game": Game::StageDive.word(),
            "seed": seed,
            "frames": st.master.len(),
            "out": a.out.display().to_string(),
            "stems": stems,
            "ko_turn": ko_turn,
            "t_ko": t_ko,
            "ko_window": [window.0, window.1],
            "lufs": levels.lufs,
            "over_band": over,
            "loop_join": {
                "smooth": join.pass,
                "step_db": number("step_db"),
                "jump": number("jump"),
            },
        }));
        return Ok(());
    }
    say(&format!(
        "Stage Dive soundtrack of seed {seed}: saved {}",
        a.out.display()
    ));
    for s in &stems {
        say(&format!("saved {s}"));
    }
    let in_window = if (window.0..=window.1).contains(&t_ko) {
        "in"
    } else {
        "outside"
    };
    say(&format!(
        "the K.O.: turn {ko_turn}, the last knock-out landing at {t_ko:.2} s, {in_window} the K.O. window ({:.0} to \
         {:.0} s)",
        window.0, window.1
    ));
    let over: Vec<String> = levels
        .over_band
        .iter()
        .map(|(name, db)| match db {
            Some(db) => format!("{name} {db:.1} dB"),
            None => format!("{name} never heard"),
        })
        .collect();
    say(&format!(
        "levels: {:.1} LUFS (the aim {:.0}); over the band {} (the aim {OVER_BAND:.0} dB, a low instrument half its \
         lows less); the loop join {:.1} dB apart, jump {:.3}: {}",
        levels.lufs,
        loud::TARGET,
        over.join(", "),
        number("step_db"),
        number("jump"),
        if join.pass { "smooth" } else { "not smooth" }
    ));
    Ok(())
}

/// A Bar Fight's K.O. as `sound` reports it, or None where the match `m` has none: its line ("the K.O. of turn 13
/// counts at 52.87 s, landed at 53.37 s: inside the K.O. window (48.5 to 53.5 s)") and its keys of the JSON (`ko_turn`,
/// `t_ko`, `t_ko_landed`, `ko_window` and `in_ko_window`). The turn is the one the fight cards name
/// ([`crate::ko_turn`]); the K.O. counts when the story counts it ([`bf_story::bar_story`], as the render's
/// K.O.-window check does: on the one of its turn, or at the aim where damage left earlier went off and made it), and
/// that is what the window judges; it landed when the last ball popped ([`Match::t_ko`]).
fn ko_report(m: &Match) -> Option<(String, Value)> {
    let st = bf_story::bar_story(m);
    let (Some(turn), Some(counts), Some(landed)) = (crate::ko_turn(&st).or(m.ko_turn), st.t_ko, m.t_ko) else {
        return None;
    };
    let (from, to) = KO_WINDOW;
    let inside = from <= counts && counts <= to;
    let place = if inside {
        "inside"
    } else if counts < from {
        "before"
    } else {
        "after"
    };
    let line = format!(
        "the K.O. of turn {turn} counts at {counts:.2} s, landed at {landed:.2} s: {place} the K.O. window ({from} to \
         {to} s)"
    );
    let keys = json!({
        "ko_turn": turn,
        "t_ko": counts,
        "t_ko_landed": landed,
        "ko_window": [from, to],
        "in_ko_window": inside,
    });
    Some((line, keys))
}

/// Saves each bus of `st` as `<bus>.wav` in `dir` (made if missing), when a stems folder is given; the paths saved.
fn save_stems(dir: Option<&Path>, st: &Soundtrack) -> Result<Vec<String>, Fail> {
    let mut stems = Vec::new();
    if let Some(dir) = dir {
        std::fs::create_dir_all(dir)
            .map_err(|e| Fail(format!("the stems folder {} cannot be made ({e}).", dir.display())))?;
        for (bus, x) in &st.stems {
            let path = dir.join(format!("{bus}.wav"));
            write_new(&path, &wav16_bytes(x))?;
            stems.push(path.display().to_string());
        }
    }
    Ok(stems)
}

/// Refuses a stems folder that is a file or holds anything.
fn empty_folder(dir: &Path) -> Done {
    match std::fs::symlink_metadata(dir) {
        Err(_) => Ok(()),
        Ok(m) if !m.is_dir() => Err(Fail(format!(
            "the stems folder {} is not a folder (a file has that name); choose another.",
            dir.display()
        ))),
        Ok(_) => {
            let full = std::fs::read_dir(dir)
                .map_err(|e| Fail(format!("the stems folder {} cannot be read ({e}).", dir.display())))?
                .next()
                .is_some();
            if full {
                return Err(Fail(format!(
                    "the stems folder {} is not empty, and ballfight never replaces a file; choose an empty or a \
                     new folder.",
                    dir.display()
                )));
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bar_matches::{first, sample, sticky, went_off};

    /// A Bar Fight's K.O. is judged by when it counts, as the story and the render's K.O.-window check count it, with
    /// when its last pop landed beside it, and named by its turn as the fight cards name it (final review A, Minor 1).
    #[test]
    fn a_bar_fights_ko_is_judged_by_when_it_counts() {
        let window = |counts: f64, landed: f64, place: &str| {
            format!("counts at {counts:.2} s, landed at {landed:.2} s: {place} the K.O. window (48.5 to 53.5 s)")
        };
        let in_window = |t: f64| (48.5..=53.5).contains(&t);
        // damage left on a ball goes off at the next turn's aim and makes the K.O. there, inside the window: it counts
        // then, and it is the turn's before, whose shot left the damage
        let m = first(sticky, |m| went_off(m) && m.t_ko.is_some_and(in_window));
        let (n, aim) = (m.ko_turn.expect("a K.O."), m.t_ko.expect("a K.O."));
        assert_eq!(aim, m.clock.t_aim(n));
        let (line, keys) = ko_report(&m).expect("a K.O.");
        let left = n - 1;
        assert_eq!(line, format!("the K.O. of turn {left} {}", window(aim, aim, "inside")));
        assert_eq!(
            keys,
            json!({"ko_turn": left, "t_ko": aim, "t_ko_landed": aim, "ko_window": [48.5, 53.5], "in_ko_window": true})
        );
        // a K.O. counts on its turn's one, though its last pop lands later in the bar
        let one = |m: &Match| m.ko_turn.map_or(0.0, |n| m.clock.t_one(n));
        let late = |m: &Match| !went_off(m) && m.t_ko.is_some_and(|t| t > one(m));
        let m = first(sample, |m| late(m) && in_window(one(m)));
        let (n, counts, landed) = (m.ko_turn, one(&m), m.t_ko.expect("a K.O."));
        let (line, keys) = ko_report(&m).expect("a K.O.");
        let turn = n.expect("a K.O.");
        assert_eq!(
            line,
            format!("the K.O. of turn {turn} {}", window(counts, landed, "inside"))
        );
        assert_eq!(
            keys,
            json!({"ko_turn": turn, "t_ko": counts, "t_ko_landed": landed, "ko_window": [48.5, 53.5], "in_ko_window": true})
        );
        // before the window, though its last pop may land inside it, and after it
        for place in ["before", "after"] {
            let m = first(sample, |m| {
                let out = if place == "before" {
                    one(m) < 48.5
                } else {
                    one(m) > 53.5
                };
                m.winner.is_some() && !went_off(m) && out
            });
            let (n, counts, landed) = (m.ko_turn.expect("a K.O."), one(&m), m.t_ko.expect("a K.O."));
            let (line, keys) = ko_report(&m).expect("a K.O.");
            assert_eq!(line, format!("the K.O. of turn {n} {}", window(counts, landed, place)));
            assert_eq!(
                (keys["t_ko"].as_f64(), keys["in_ko_window"].as_bool()),
                (Some(counts), Some(false))
            );
        }
        // a match with no K.O. has no report
        assert_eq!(ko_report(&first(sample, |m| m.winner.is_none())), None);
    }
}
