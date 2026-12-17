//! `ballfight frame <fight.toml> (--frame N | --t T) --out f.png [--up] [--seed N | --rec F]`: draw one frame of
//! the video (360 x 640, or 1080 x 1920 with `--up`) as a PNG. A Stage Dive file (`game = "stage_dive"`) is played
//! from its seed and drawn by its own picture; it has no recordings, so `--rec` and `--mute` are boxing's alone.

use std::path::PathBuf;
use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_export::output::png_bytes;
use bf_picture::Rgb8;
use bf_picture::config::NF;
use bf_picture::ring::upscale3;
use bf_stagedive::play::Setup;
use serde_json::json;

use crate::{Ctx, Done, Fail, need_ko, new_file, read_fight, say, say_json, seed_of, stopped, the_fight, write_new};

#[derive(clap::Args)]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The frame, from 0 (the video has 1,830).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u64).range(0..NF as u64),
          required_unless_present = "t", conflicts_with = "t")]
    frame: Option<u64>,
    /// The frame at this time instead, in seconds from the start (0 to 61, at 30 frames a second).
    #[arg(long, value_name = "T", value_parser = time)]
    t: Option<f64>,
    /// The PNG to write (a new file).
    #[arg(long, value_name = "FILE")]
    out: PathBuf,
    /// Write it at the video's size, 1080 x 1920 (three times each way).
    #[arg(long)]
    up: bool,
    /// The seed to fight (default: the fight file's).
    #[arg(long, value_name = "N", conflicts_with = "rec")]
    seed: Option<u64>,
    /// Read this recording instead of fighting the seed.
    #[arg(long, value_name = "FILE")]
    rec: Option<PathBuf>,
    /// Leave fighter K's own effects out (0 or 1), as the every-arena check does (dev).
    #[arg(long, value_name = "K", value_parser = clap::value_parser!(u64).range(0..2))]
    mute: Option<u64>,
}

/// A time in the video, in seconds.
fn time(text: &str) -> Result<f64, String> {
    let t: f64 = text.parse().map_err(|_| format!("{text} is not a number of seconds"))?;
    let last = (NF - 1) as f64 / 30.0;
    if (0.0..=last).contains(&t) {
        Ok(t)
    } else {
        Err(format!(
            "{text} is not a time in the video; give 0 to {last:.2} seconds"
        ))
    }
}

/// The frame asked for: `--frame`, else the frame at `--t`.
fn frame_of(a: &Args) -> usize {
    match (a.frame, a.t) {
        (Some(f), _) => usize::try_from(f).unwrap_or(0),
        (None, Some(t)) => ((t * 30.0).round() as usize).min(NF - 1),
        (None, None) => 0,
    }
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let (ff, _) = read_fight(&a.fight)?;
    if ff.game == Game::StageDive {
        return run_dive(a, ctx, &ff);
    }
    bf_content::validate(&ff).map_err(|e| Fail(format!("{}: {e}.", a.fight.display())))?;
    new_file(&a.out)?;
    let rec = the_fight(&ff, &a.fight, a.rec.as_deref(), a.seed, true)?;
    need_ko(&rec)?;
    stopped(ctx, "the frame")?;
    let seed = rec.seed;
    let mut pic =
        bf_content::build_picture(Arc::new(rec), &ff).map_err(|e| Fail(format!("{}: {e}.", a.fight.display())))?;
    if let Some(k) = a.mute {
        pic.mute_effects(usize::try_from(k).unwrap_or(0));
    }
    stopped(ctx, "the frame")?;
    let f = frame_of(a);
    let (img, _, report) = pic.frame_reported(f);
    if report.hull_errors != 0 {
        return Err(Fail(format!(
            "frame {f} cannot be drawn the way the reference does ({} of its shapes were refused), so it was not \
             written.",
            report.hull_errors
        )));
    }
    saved(a, ctx, seed, f, img)
}

/// A Stage Dive file's frame: the match of the seed, drawn by its own picture.
fn run_dive(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let path = a.fight.display();
    if a.rec.is_some() || a.mute.is_some() {
        return Err(Fail(format!(
            "{path} is a Stage Dive, which has no recordings or muted effects: give --seed N alone."
        )));
    }
    ff.validate(&bf_content::name_status)
        .map_err(|e| Fail(format!("{path}: {e}.")))?;
    new_file(&a.out)?;
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let setup = Setup::from_fight_file(ff, seed).map_err(|e| Fail(format!("{path}: {e}.")))?;
    let m = bf_stagedive::play::run(&setup, true);
    if m.winner.is_none() {
        return Err(Fail(format!(
            "seed {seed} has no K.O. before the turns run out, so it has no video; choose another seed."
        )));
    }
    stopped(ctx, "the frame")?;
    let pic = bf_content::build_dive_picture(Arc::new(m), ff, 30).map_err(|e| Fail(format!("{path}: {e}.")))?;
    let f = frame_of(a);
    saved(a, ctx, seed, f, pic.frame(f))
}

/// Writes frame `f` of seed `seed` (scaled up with `--up`) and says so.
fn saved(a: &Args, ctx: &Ctx, seed: u64, f: usize, img: Rgb8) -> Done {
    let img = if a.up { upscale3(&img) } else { img };
    write_new(&a.out, &png_bytes(&img))?;
    if ctx.json {
        say_json(&json!({
            "seed": seed,
            "frame": f,
            "width": img.w,
            "height": img.h,
            "out": a.out.display().to_string(),
        }));
    } else {
        say(&format!("frame {f} of seed {seed}: saved {}", a.out.display()));
    }
    Ok(())
}
