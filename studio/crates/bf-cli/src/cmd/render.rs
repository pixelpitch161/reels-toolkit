//! `ballfight render <fight.toml> --out <folder> [--seed N | --rec F] [--frames A:B] [--encode best|faster]`: render
//! the video through the render job (`bf_export::run_job`) into a new folder inside `--out`, and inherit its rules:
//! the folder is `<a>_vs_<b>` (or `<a>_vs_<b>_seed<N>` when that is taken; both taken is refused before any work),
//! nothing is ever replaced, and a failure or Ctrl+C leaves nothing behind. `--frames A:B` renders a clip of frames
//! A to B-1 (a folder `<a>_vs_<b>_frames<A>-<B>` holding only the mp4; the whole-video checks are left out).
//! `--encode faster` encodes with the Faster setting (a faster x264 preset, nothing else changed); its folder also
//! holds `encoding.txt`, saying so. The default, `best`, is the series' own encode, byte for byte. `--fps 60` makes
//! a 60 fps video (the same fight and sound, its picture drawn twice as often: 3,660 frames, so `--frames` counts
//! those).

use std::ops::Range;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bf_export::{CheckResult, EncodeSpeed, ExportError, JobEvent, JobOpts, run_job};
use bf_picture::config::NF;
use serde_json::json;

use crate::cmd::check::{check_json, check_line};
use crate::{Ctx, Done, Fail, encode_speed, load_fight, need_ko, note, say, say_json, the_fight};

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
    let mut ff = load_fight(&a.fight)?;
    crate::music_flags(&mut ff, &a.fight, a.arrangement.as_ref(), a.music_seed)?;
    if std::fs::metadata(&a.out).is_ok_and(|m| !m.is_dir()) {
        return Err(Fail(format!(
            "the output folder {} is not a folder (a file has that name), so nothing was made; choose another.",
            a.out.display()
        )));
    }
    if let Some(seed) = a.seed {
        ff.seed = Some(seed);
        bf_content::validate(&ff).map_err(|e| Fail(format!("--seed {seed}: {e}.")))?;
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
    let folder = run_job(&ff, Arc::new(rec), &opts, &on, cancel).map_err(|e| match e {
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
    let checks = checks.into_inner().unwrap_or_else(|e| e.into_inner());
    if ctx.json {
        say_json(&json!({
            "folder": folder.display().to_string(),
            "seed": ff.seed,
            "encode": a.encode.name(),
            "checks": checks.iter().map(check_json).collect::<Vec<_>>(),
        }));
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
