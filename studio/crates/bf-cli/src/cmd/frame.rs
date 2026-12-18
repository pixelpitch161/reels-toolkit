//! `ballfight frame <fight.toml> (--frame N | --t T) --out f.png [--up] [--seed N | --rec F]`: draw one frame of the
//! video (360 x 640, or 1080 x 1920 with `--up`) as a PNG, by its number or by the time it shows, in seconds.
//!
//! A Bar Fight's frame is drawn from the match of its seed ([`bf_content::build_bar_picture`]); `--rec`, which reads
//! a boxing recording, and `--mute`, which leaves a boxing fighter's own effects out, are refused for one.
//!
//! A Stage Dive file (`game = "stage_dive"`) is played from its seed and drawn by its own picture; it has no
//! recordings, so `--rec` and `--mute` are boxing's alone.

use std::path::PathBuf;
use std::sync::Arc;

use bf_core::fightfile::{FightFile, Game};
use bf_export::output::png_bytes;
use bf_picture::Rgb8;
use bf_picture::config::{DUR, FPS, NF};
use bf_picture::ring::upscale3;
use bf_stagedive::play::Setup;
use serde_json::json;

use crate::{Ctx, Done, Fail, need_ko, new_file, read_fight, say, say_json, seed_of, stopped, the_fight, write_new};

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("when").required(true).args(["frame", "t"])))]
pub struct Args {
    /// The fight file.
    fight: PathBuf,
    /// The frame, from 0 (the video has 1,830).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(u64).range(0..NF as u64))]
    frame: Option<u64>,
    /// Or the time, in seconds from the start of the video (under 61): the frame showing then.
    #[arg(long, value_name = "T", value_parser = seconds)]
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

/// A time in the video, in seconds: from 0 to under its 61.
fn seconds(text: &str) -> Result<f64, String> {
    let t: f64 = text
        .parse()
        .map_err(|_| format!("{text:?} is not a number of seconds"))?;
    if (0.0..DUR).contains(&t) {
        Ok(t)
    } else {
        Err(format!(
            "{text} s is not in the video, which runs from 0 to under {DUR} s"
        ))
    }
}

/// The frame asked for in a video of `nf` frames at `fps` frames a second: `--frame`, or the frame showing at `--t`.
fn frame_of(a: &Args, fps: u32, nf: usize) -> usize {
    let f = match (a.frame, a.t) {
        (Some(f), _) => usize::try_from(f).unwrap_or(usize::MAX),
        // a hair over, so a time typed to the frame's start (0.7 s, frame 21) is that frame and not the one before
        (None, Some(t)) => (t * f64::from(fps) + 1e-6).floor() as usize,
        (None, None) => 0,
    };
    f.min(nf.saturating_sub(1))
}

pub fn run(a: &Args, ctx: &Ctx) -> Done {
    let (ff, _) = read_fight(&a.fight)?;
    if ff.game == Game::StageDive {
        return run_dive(a, ctx, &ff);
    }
    crate::content_checked(&ff, &a.fight)?;
    if ff.game == Game::BarFight {
        return bar_fight(a, ctx, &ff);
    }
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
    let f = frame_of(a, FPS, NF);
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
    let f = frame_of(a, FPS, NF);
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

/// [`run`] for a Bar Fight: the frame of the match of the seed (`--seed`, else the file's), which must end by K.O.
fn bar_fight(a: &Args, ctx: &Ctx, ff: &FightFile) -> Done {
    let file = a.fight.display();
    if a.rec.is_some() {
        return Err(crate::bar_rec_refused(&a.fight));
    }
    if a.mute.is_some() {
        return Err(Fail(format!(
            "{file} is a Bar Fight, and --mute leaves out a boxing fighter's own effects; leave it out."
        )));
    }
    new_file(&a.out)?;
    let seed = seed_of(ff, &a.fight, a.seed)?;
    let m = crate::bar_match(ff, &a.fight, seed, true)?;
    crate::bar_need_ko(&m)?;
    stopped(ctx, "the frame")?;
    let pic = bf_content::build_bar_picture(Arc::new(m), ff).map_err(|e| Fail(format!("{file}: {e}.")))?;
    stopped(ctx, "the frame")?;
    let f = frame_of(a, pic.fps(), pic.nf());
    let t = f as f64 / f64::from(pic.fps());
    let img = pic.frame(f);
    let img = if a.up { upscale3(&img) } else { img };
    write_new(&a.out, &png_bytes(&img))?;
    if ctx.json {
        say_json(&json!({
            "game": Game::BarFight.word(),
            "seed": seed,
            "frame": f,
            "t": t,
            "width": img.w,
            "height": img.h,
            "out": a.out.display().to_string(),
        }));
    } else {
        say(&format!(
            "Bar Fight frame {f} ({t:.2} s) of seed {seed}: saved {}",
            a.out.display()
        ));
    }
    Ok(())
}
