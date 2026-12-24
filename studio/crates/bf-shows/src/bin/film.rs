//! The bench for the whole picture: moments of a real match just as its video has them, its own camera, cards, bars and
//! numbers over the page; as a sheet, or as a moving strip. From `studio/`:
//!
//! ```text
//! cargo run --profile show -p bf-shows --bin film -- TRUMPET TUBA                     what matters, on one sheet
//! cargo run --profile show -p bf-shows --bin film -- TRUMPET TUBA --at 0:4:0.25       a run of moments
//! cargo run --profile show -p bf-shows --bin film -- TRUMPET TUBA --at 47:56 --strip /tmp/end.mp4
//! cargo run --profile show -p bf-shows --bin film -- TRUMPET TUBA --told              its turns in words
//! ```

use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;

use bf_barfight::time::ko_turns;
use bf_barfight::world::StatusKind;
use bf_barfight::{Hit, Match, Play, Turn};
use bf_content::bar_match;
use bf_picture::img::Rgb8;
use bf_shows::sheet::{encode, grid, shrink, write_png};
use bf_shows::{build_bar_picture, turns};
use rayon::prelude::*;

const HELP: &str = "film FIGHTER FIGHTER [options]

  Draws moments of a real match between the two as their video has them: 360x640 frames with the match's own camera,
  cards, bars and numbers.

  --at LIST       the moments, in seconds of the video: 0,2.5,49 or a run from:to or from:to:step (a run without a step
                  takes every frame for --strip, a second for a sheet). Without it the sheet shows what matters: the
                  opening, the first turn, a special, a glass that bursts, a pop, the K.O. and what follows it, the last
                  frame
  --seed N        the match (else the first one whose K.O. lands in its window)
  --balls N       how many balls a side (3)
  --bpm N         the tempo (118)
  --cover X       the cover, 0 to 1 (0.5)
  --cols N        frames in a row (6)
  --scale N       how many times bigger the sheet or the strip is than the frame (1)
  --shrink N      how many times smaller (4 is the small picture a phone shows in a list)
  --strip FILE    the run of --at moving, at 30 frames a second, into an .mp4 or a .gif (needs ffmpeg)
  --out FILE      where the sheet goes (/tmp/shows/film_<fighter>_<fighter>.png)
  --told          the match in words: every turn with its shot, its hits and when
";

struct Opts {
    pair: [String; 2],
    at: Option<String>,
    seed: Option<u64>,
    balls: u8,
    bpm: f64,
    cover: Option<f64>,
    cols: usize,
    scale: usize,
    shrink: usize,
    strip: Option<PathBuf>,
    out: Option<PathBuf>,
    told: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("film: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let Some(o) = opts()? else {
        say(HELP.trim_end());
        return Ok(());
    };
    let mut ff = turns::fight([&o.pair[0], &o.pair[1]], o.balls, o.bpm)?;
    if let Some(cover) = o.cover {
        ff.bar.cover = cover;
    }
    let m = match o.seed {
        Some(seed) => Arc::new(bar_match(&ff, seed).map_err(|e| e.to_string())?),
        None => {
            let mut found = None;
            turns::matches(&ff, 2000, |m, _| {
                if m.ko_turn.is_some_and(|n| ko_turns(&m.clock).contains(&n)) {
                    found = Some(Arc::clone(m));
                }
                found.is_some()
            })?;
            found.ok_or("no match of the first 2,000 ends in its window: give a --seed")?
        }
    };
    ff.seed = Some(m.seed);
    if o.told {
        told(&m);
        return Ok(());
    }
    let pic = build_bar_picture(Arc::clone(&m), &ff).map_err(|e| e.to_string())?;
    let step = if o.strip.is_some() { 1.0 / 30.0 } else { 1.0 };
    let at = match &o.at {
        Some(list) => moments(list, step)?,
        None => what_matters(&m),
    };
    let last = pic.nf() - 1;
    let frames: Vec<Rgb8> = (at.par_iter())
        .map(|t| pic.frame(((t * f64::from(pic.fps())).round() as usize).min(last)))
        .map(|img| if o.shrink > 1 { shrink(&img, o.shrink) } else { img })
        .collect();
    let to = match (&o.strip, &o.out) {
        (Some(to), _) => {
            encode(&frames, 30.0, o.scale, to)?;
            to.clone()
        }
        (None, out) => {
            let name = o.pair.join("_").to_lowercase().replace(' ', "_");
            let to = (out.clone()).unwrap_or_else(|| PathBuf::from(format!("/tmp/shows/film_{name}.png")));
            write_png(&to, &grid(&frames, o.cols.min(frames.len()), o.scale))?;
            to
        }
    };
    let times: Vec<String> = at.iter().map(|t| format!("{t:.2}")).collect();
    say(format_args!(
        "match {} ({} frames: {})",
        m.seed,
        frames.len(),
        if times.len() > 40 {
            "a run".into()
        } else {
            times.join(" ")
        }
    ));
    say(format_args!("{}", to.display()));
    Ok(())
}

/// Writes `line` out; a reader that has gone away is no matter.
fn say(line: impl std::fmt::Display) {
    let _ = writeln!(std::io::stdout(), "{line}");
}

/// Whether the hit `h` of the turn `t` bursts a glass of its ball that goes on in the next.
fn bursts(t: &Turn, h: &Hit) -> bool {
    (t.status.iter()).any(|st| st.what == StatusKind::Shell && st.ball == h.ball && st.t == h.t)
}

/// The moments that matter: the opening, turn 1, the first special, the first glass that bursts, the first pop, the K.O.,
/// what follows it and the last frame.
fn what_matters(m: &Match) -> Vec<f64> {
    let beat = m.clock.bar / 4.0;
    let mut at = vec![0.0, 3.0 * beat];
    let turn = |at: &mut Vec<f64>, turn: &Turn| at.extend([-2.0, -0.5, 0.0, 0.6, 2.0].map(|b| turn.t_one + b * beat));
    if let Some(first) = m.turns.first() {
        turn(&mut at, first);
    }
    if let Some(special) = m.turns.iter().find(|t| matches!(t.play, Play::Special { .. })) {
        turn(&mut at, special);
    }
    if let Some((t, h)) = (m.turns.iter()).find_map(|t| t.hits.iter().find(|h| bursts(t, h)).map(|h| (t, h))) {
        at.extend([-0.5, 0.0].map(|b| t.t_one + b * beat));
        at.extend([0.0, 0.6, 1.0, 2.0].map(|b| h.t + b * beat));
    }
    if let Some(pop) = m.turns.iter().find(|t| t.hits.iter().any(|h| h.popped)) {
        turn(&mut at, pop);
    }
    if let Some(ko) = m.t_ko {
        at.extend([-2.0, -0.4, 0.0, 0.6, 1.2, 2.2, 3.2, 4.5, 6.5, 9.0].map(|b| ko + b * beat));
    }
    at.extend([58.5, 60.0, 60.96]);
    at.retain(|t| (0.0..61.0).contains(t));
    at.sort_by(f64::total_cmp);
    at
}

/// The match in words.
fn told(m: &Match) {
    let name = |i: usize| format!("{} {}", m.names[m.balls[i].side.index()], m.balls[i].idx + 1);
    say(format_args!(
        "match {}: {} against {}, {} bars at {:.2} bpm, a beat {:.3} s",
        m.seed,
        m.names[0],
        m.names[1],
        m.clock.bars,
        m.clock.bpm,
        m.clock.bar / 4.0
    ));
    for t in &m.turns {
        let what = match &t.play {
            Play::Special { level, name, form } => format!("{level:?} {name} ({form:?})"),
            play => format!("{play:?}"),
        };
        let who = t.ball.map_or_else(|| m.names[t.side.index()].clone(), name);
        say(format_args!(
            "{:>3}  aims {:6.2}  hits {:6.2}  {who}: {what}",
            t.n, t.t_aim, t.t_one
        ));
        for h in &t.hits {
            let how = match (h.popped, h.shielded, h.friendly) {
                _ if bursts(t, h) => ", a glass bursts",
                (true, _, true) => ", its own, popped",
                (true, ..) => ", popped",
                (_, true, _) => ", a dome took it",
                (_, _, true) => ", its own",
                _ => "",
            };
            say(format_args!(
                "       {:6.2}  {} -{:.0}{how}",
                h.t,
                name(h.ball),
                h.damage
            ));
        }
        for k in &t.knocks {
            say(format_args!(
                "       {:6.2}  {} is knocked away, to {:.0}, {:.0}",
                k.t,
                name(k.ball),
                k.x,
                k.y
            ));
        }
    }
    match (m.winner, m.t_ko) {
        (Some(side), Some(t)) => say(format_args!("K.O. at {t:.2} s: {} wins", m.names[side.index()])),
        _ => say(format_args!("no K.O.")),
    }
}

fn moments(s: &str, step: f64) -> Result<Vec<f64>, String> {
    let mut out = Vec::new();
    for part in s.split(',') {
        let run: Vec<f64> = part.split(':').map(number).collect::<Result<_, _>>()?;
        let (from, to, step) = match run[..] {
            [at] => (at, at, 1.0),
            [from, to] => (from, to, step),
            [from, to, step] => (from, to, step),
            _ => return Err(format!("{part} is no moment and no run from:to:step")),
        };
        if step <= 0.0 || to < from {
            return Err(format!("{part} is no run from:to:step"));
        }
        out.extend((0..=((to - from) / step + 1e-9) as usize).map(|i| from + i as f64 * step));
    }
    Ok(out)
}

fn number(s: &str) -> Result<f64, String> {
    s.trim().parse().map_err(|_| format!("{s} is no number"))
}

fn opts() -> Result<Option<Opts>, String> {
    let mut pair = Vec::new();
    let mut o = Opts {
        pair: [String::new(), String::new()],
        at: None,
        seed: None,
        balls: 3,
        bpm: 118.0,
        cover: None,
        cols: 6,
        scale: 1,
        shrink: 1,
        strip: None,
        out: None,
        told: false,
    };
    let words: Vec<String> = std::env::args().skip(1).collect();
    let mut words = words.iter();
    while let Some(w) = words.next() {
        let (w, given) = w
            .split_once('=')
            .map_or((w.as_str(), None), |(w, v)| (w, Some(v.to_string())));
        let mut value = || {
            given
                .clone()
                .or_else(|| words.next().cloned())
                .ok_or(format!("{w} needs a value"))
        };
        let whole = |v: String| {
            v.parse::<usize>()
                .ok()
                .filter(|n| *n > 0)
                .ok_or(format!("{v} is no whole number"))
        };
        match w {
            "-h" | "--help" => return Ok(None),
            "--at" => o.at = Some(value()?),
            "--seed" => o.seed = Some(whole(value()?)? as u64),
            "--balls" => o.balls = whole(value()?)?.min(4) as u8,
            "--bpm" => o.bpm = number(&value()?)?,
            "--cover" => o.cover = Some(number(&value()?)?),
            "--cols" => o.cols = whole(value()?)?,
            "--scale" => o.scale = whole(value()?)?,
            "--shrink" => o.shrink = whole(value()?)?,
            "--strip" => o.strip = Some(PathBuf::from(value()?)),
            "--out" => o.out = Some(PathBuf::from(value()?)),
            "--told" => o.told = true,
            _ if w.starts_with("--") => return Err(format!("no option {w} (--help lists them)")),
            _ => pair.push(w.to_uppercase()),
        }
    }
    match <[String; 2]>::try_from(pair) {
        Ok(pair) => o.pair = pair,
        Err(_) => return Ok(None),
    }
    Ok(Some(o))
}
