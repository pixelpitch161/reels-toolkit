//! `ballfight render <fight.toml> --out <folder> [--seed N | --rec F] [--frames A:B] [--encode best|faster]`: render
//! the video through the render job (`bf_export::run_job`) into a new folder inside `--out`, and inherit its rules:
//! the folder is `<a>_vs_<b>` (or `<a>_vs_<b>_seed<N>` when that is taken; both taken is refused before any work),
//! nothing is ever replaced, and a failure or Ctrl+C leaves nothing behind. `--frames A:B` renders a clip of frames
//! A to B-1 (a folder `<a>_vs_<b>_frames<A>-<B>` holding only the mp4; the whole-video checks are left out).
//! `--encode faster` encodes with the Faster setting (a faster x264 preset, nothing else changed); its folder also
//! holds `encoding.txt`, saying so. The default, `best`, is the series' own encode, byte for byte. `--fps 60` makes
//! a 60 fps video (the same fight and sound, its picture drawn twice as often: 3,660 frames, so `--frames` counts
//! those).
//!
//! A Bar Fight file is rendered as a Bar Fight (`bf_export::run_bar_job`): the match of its seed, with the same
//! folder, options and output; its `--json` also names the game. A Bar Fight is fought from its seed, so `--rec`,
//! which reads a boxing recording, is refused for it.
//!
//! A Stage Dive file (`game = "stage_dive"`) is played from its seed (`--seed N` or the file's) and rendered by
//! its own job (`bf_export::run_dive_job`); it has no recordings or arrangements, so `--rec` and `--arrangement` are
//! boxing's alone.

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bf_core::fightfile::{FightFile, Game};
use bf_export::{CheckResult, EncodeSpeed, ExportError, JobEvent, JobOpts, run_bar_job, run_dive_job, run_job};
use bf_picture::config::NF;
use serde_json::json;

use crate::cmd::check::{check_json, check_line};
use crate::cmd::dive;
use crate::{Ctx, Done, Fail, encode_speed, load_fight, need_ko, note, read_fight, say, say_json, seed_of, the_fight};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The output folder; the video's own folder is made inside it.
    #[arg(long, value_name = "FOLDER")]
    out: PathBuf,
    /// The seed to fight (default: the fight file's); the fight file saved beside the video names it.
    #[arg(long, value_name = "N", conflicts_with = "rec")]
    seed: Option<u64>,
    /// Render this recording instead of fighting the seed.
    #[arg(long, value_name = "FILE")]
    rec: Option<PathBuf>,
    /// The arrangement to play: classic or composed (default: the fight file's); the saved fight file names it.
    #[arg(long, value_name = "NAME", value_parser = crate::arrangement)]
    arrangement: Option<String>,
    /// The composer's seed (default: the fight file's music seed); the saved fight file names it.
    #[arg(long, value_name = "N")]
    music_seed: Option<u64>,
    /// Only frames A to B-1 (a clip for a quick look), for example 0:90.
    #[arg(long, value_name = "A:B", value_parser = clip)]
    frames: Option<Range<usize>>,
    /// The encoder setting: best (the series' own, the default) or faster (a quicker encode, a larger file).
    #[arg(long, value_name = "SETTING", default_value = "best", value_parser = encode_speed)]
    pub encode: EncodeSpeed,
    /// Frames a second: 30 (the series' own, the default) or 60 (smoother; about twice as long to make).
    #[arg(long, value_name = "N", default_value = "30", value_parser = crate::frame_rate)]
    pub fps: u32,
}

/// `A:B` as a stretch of the video's frames.
fn clip(text: &str) -> Result<Range<usize>, String> {
    // (60 fps has twice the frames; the render refuses a stretch past the end of a 30 fps video)
    let most = 2 * NF;
    let bad = || {
        format!(
            "give A:B, the first frame and the frame after the last, with A below B and B at most {NF} ({most} at 60 fps)"
        )
    };
    let (a, b) = text.split_once(':').ok_or_else(bad)?;
    let (a, b): (usize, usize) = (
        a.trim().parse().map_err(|_| bad())?,
        b.trim().parse().map_err(|_| bad())?,
    );
    if a < b && b <= most {
        Ok(a..b)
    } else {
        Err(format!("{text} is not a stretch of the video's frames: {}", bad()))
    }
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    if read_fight(&a.fight)?.0.game == Game::StageDive {
        return run_dive(a, ctx);
    }
    let mut ff = load_fight(&a.fight)?;
    crate::music_flags(&mut ff, &a.fight, a.arrangement.as_ref(), a.music_seed)?;
    out_is_a_folder(a)?;
    if let Some(seed) = a.seed {
        ff.seed = Some(seed);
        bf_content::validate(&ff).map_err(|e| Fail(format!("--seed {seed}: {e}.")))?;
    }
    if ff.game == Game::BarFight {
        return bar_fight(a, ctx, ff);
    }
    let rec = the_fight(&ff, &a.fight, a.rec.as_deref(), a.seed, true)?;
    match ff.seed {
        Some(s) if s != rec.seed => {
            return Err(Fail(format!(
                "the recording is the fight of seed {}, but the fight file says seed {s}, so they do not belong \
                 together.",
                rec.seed
            )));
        }
        _ => ff.seed = Some(rec.seed),
    }
    need_ko(&rec)?;
    let rec = Arc::new(rec);
    let (folder, checks) = render_with(a, ctx, |opts, on, cancel| run_job(&ff, rec, opts, on, cancel))?;
    saved(a, ctx, &folder, ff.seed, &checks, None)
}

/// `ballfight render` of a Bar Fight file: the match of its seed (`--seed`, else the file's), rendered by the Bar
/// Fight job.
fn bar_fight(a: &Args, ctx: &Ctx, mut ff: FightFile) -> Done {
    if a.rec.is_some() {
        return Err(crate::bar_rec_refused(&a.fight));
    }
    let seed = seed_of(&ff, &a.fight, a.seed)?;
    ff.seed = Some(seed);
    let m = crate::bar_match(&ff, &a.fight, seed, true)?;
    crate::bar_need_ko(&m)?;
    let m = Arc::new(m);
    let (folder, checks) = render_with(a, ctx, |opts, on, cancel| run_bar_job(&ff, m, opts, on, cancel))?;
    saved(a, ctx, &folder, ff.seed, &checks, Some(Game::BarFight))
}

/// A Stage Dive file's video: the match of the seed, rendered by its own job.
fn run_dive(a: &Args, ctx: &Ctx) -> Done {
    let path = a.fight.display();
    let (mut ff, _) = read_fight(&a.fight)?;
    dive::no_recording(&a.fight, a.rec.as_deref())?;
    if a.arrangement.is_some() {
        return Err(Fail(format!(
            "{path} is a Stage Dive, whose music has one arrangement: leave --arrangement out."
        )));
    }
    if let Some(s) = a.music_seed {
        ff.music.music_seed = s;
    }
    dive::checked(&ff, &a.fight)?;
    out_is_a_folder(a)?;
    let seed = seed_of(&ff, &a.fight, a.seed)?;
    ff.seed = Some(seed);
    let m = dive::play(&ff, &a.fight, seed, true)?;
    if m.t_ko.is_none() {
        return Err(Fail(format!(
            "seed {seed} has no K.O. before the turns run out, so it has no video; choose another seed (ballfight \
             search lists seeds that fit)."
        )));
    }
    let m = Arc::new(m);
    let (folder, checks) = render_with(a, ctx, |opts, on, cancel| run_dive_job(&ff, m, opts, on, cancel))?;
    saved(a, ctx, &folder, ff.seed, &checks, None)
}

/// Refuses an output folder that is a file.
fn out_is_a_folder(a: &Args) -> Done {
    if std::fs::metadata(&a.out).is_ok_and(|m| !m.is_dir()) {
        return Err(Fail(format!(
            "the output folder {} is not a folder (a file has that name), so nothing was made; choose another.",
            a.out.display()
        )));
    }
    Ok(())
}

/// Runs the render job `job` (boxing's, a Bar Fight's or a Stage Dive's) with the command's options, telling its
/// stages, its frames (every 2 s) and its checks on stderr as they come, and gives the video's folder and the checks'
/// results.
fn render_with(
    a: &Args,
    ctx: &Ctx,
    job: impl FnOnce(&JobOpts, &(dyn Fn(JobEvent) + Sync), &AtomicBool) -> Result<PathBuf, ExportError>,
) -> Result<(PathBuf, Vec<CheckResult>), Fail> {
    let opts = JobOpts {
        out_root: a.out.clone(),
        workers: ctx.workers,
        frames: a.frames.clone(),
        speed: a.encode,
        fps: a.fps,
    };
    let checks: Mutex<Vec<CheckResult>> = Mutex::new(Vec::new());
    let last = Mutex::new(Instant::now());
    let on = |ev: JobEvent| match ev {
        JobEvent::Stage(s) => note(&format!("render: {s}")),
        JobEvent::Progress { done, total, seconds } => {
            let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
            if done == total || last.elapsed() >= Duration::from_secs(2) {
                *last = Instant::now();
                note(&format!("render: frame {done} of {total} ({seconds:.1} s)"));
            }
        }
        JobEvent::Check(r) => {
            note(&format!("render: {}", check_line(&r)));
            checks.lock().unwrap_or_else(|e| e.into_inner()).push(r);
        }
        JobEvent::Done(_) => {}
    };
    let cancel: &AtomicBool = ctx.cancel;
    let folder = job(&opts, &on, cancel).map_err(|e| match e {
        ExportError::Cancelled(why) => {
            let mut why = why;
            if let Some(c) = why.get(..1) {
                why = c.to_lowercase() + &why[1..];
            }
            Fail(format!("the render was stopped (Ctrl+C): {why}"))
        }
        e => Fail(e.to_string()),
    })?;
    if cancel.load(Ordering::SeqCst) {
        note("render: Ctrl+C came after the video was saved");
    }
    Ok((folder, checks.into_inner().unwrap_or_else(|e| e.into_inner())))
}

/// Says where the video was saved: its folder (and the encoder setting when it is not the series' own), or as JSON
/// the folder, the seed, the setting and every check, with the game for a Bar Fight (`game`).
fn saved(a: &Args, ctx: &Ctx, folder: &Path, seed: Option<u64>, checks: &[CheckResult], game: Option<Game>) -> Done {
    if ctx.json {
        let mut v = json!({
            "folder": folder.display().to_string(),
            "seed": seed,
            "encode": a.encode.name(),
            "checks": checks.iter().map(check_json).collect::<Vec<_>>(),
        });
        if let Some(game) = game {
            v["game"] = json!(game.word());
        }
        say_json(&v);
    } else if a.encode == EncodeSpeed::Best {
        say(&format!("saved {}", folder.display()));
    } else {
        say(&format!(
            "saved {} (encoded with the {} setting, x264 preset {})",
            folder.display(),
            a.encode.name(),
            a.encode.preset()
        ));
    }
    Ok(())
}
