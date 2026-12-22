//! Stage Dive's look: named moments of the four fights in `studio/fights/dive/`, found by rule from the recorded
//! match, for judging the picture by eye.
//!
//! `DIVE_LOOK_OUT=dir cargo test --release -p bf-content --test dive_look -- --ignored stills` writes them there,
//! 1080 x 1920 (`<fight>_<number>_<moment>.png`), with a contact sheet a fight at a third of the size
//! (`<fight>_sheet.png`). `DIVE_LOOK=name,name` keeps the fights and moments whose file names hold one of the names.
//! `DIVE_LOOK_FIGHTS=dir` looks at the fight files in another folder.
//! `DIVE_LOOK_AT=t,t` looks at those times (seconds; `ko+0.3`: after the K.O.) instead of the moments.
//! `timings` prints how long a frame takes on one thread.
//! `strip` writes the camera's way through three turns or the end in small stills (`DIVE_LOOK_STRIP`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use bf_core::fightfile::FightFile;
use bf_picture::dive::DivePicture;
use bf_picture::img::{Img, Rgb8};
use bf_stagedive::play::{Setup, run};
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::time::VIDEO;

/// A fight of `studio/fights/dive/`: its file's name, its match and its picture.
struct Fight {
    name: String,
    m: Arc<Match>,
    pic: DivePicture,
}

/// The four fights, in their files' order, played from their files' seeds.
fn fights() -> Vec<Fight> {
    let ours = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights/dive");
    let dir = std::env::var_os("DIVE_LOOK_FIGHTS").map_or(ours, PathBuf::from);
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the Stage Dive fights")
        .map(|e| e.expect("a file").path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml"))
        .collect();
    files.sort();
    files
        .iter()
        .map(|path| {
            let ff = FightFile::parse(&std::fs::read_to_string(path).expect("the file")).expect("a fight file");
            let seed = ff.seed.unwrap_or(0);
            let m = Arc::new(run(&Setup::from_fight_file(&ff, seed).expect("the set-up"), true));
            Fight {
                name: path.file_stem().expect("a name").to_string_lossy().into_owned(),
                pic: bf_content::build_dive_picture(m.clone(), &ff, 30).expect("the picture"),
                m,
            }
        })
        .collect()
}

/// The times `DIVE_LOOK_AT` names, if it is set.
fn asked(m: &Match) -> Option<Vec<(String, f64)>> {
    let at = std::env::var("DIVE_LOOK_AT").ok()?;
    let time = |s: &str| match s.strip_prefix("ko") {
        Some(after) => m.t_ko.map(|k| k + after.parse().unwrap_or(0.0)),
        None => s.parse().ok(),
    };
    Some(
        at.split(',')
            .filter_map(|s| Some((format!("at_{s}"), time(s)?)))
            .collect(),
    )
}

/// The moments worth a look in `m`: a name and a time each, in time order.
fn moments(m: &Match) -> Vec<(String, f64)> {
    let (bar, beat) = (m.clock.bar, m.clock.bar / 4.0);
    let last = (f64::from(m.clock.bars) - 1.0) * bar;
    let mut all = vec![("lineup".to_string(), 0.6 * bar), ("last".to_string(), VIDEO - 0.04)];
    let mut add = |name: &str, t: Option<f64>| all.extend(t.map(|t| (name.to_string(), t)));
    let played = || m.turns.iter().filter(|t| t.mover.is_some());
    add("windup", played().next().map(|t| t.t_one - 0.6 * beat));
    add("push", played().find(|t| !t.events.is_empty()).map(|t| t.t_one + 0.07));
    let edge = m.turns.iter().find(|t| !t.teetering.is_empty() && t.outs.is_empty());
    add("teeter", edge.map(|t| t.t_end - 0.1));
    let out = m.turns.iter().flat_map(|t| &t.outs).find(|o| !o.hole);
    add("dive", out.map(|o| o.t - 0.18));
    add("catch", out.map(|o| o.t + 0.25));
    add("carried", out.map(|o| o.t + 1.6));
    let hole = m.turns.iter().flat_map(|t| &t.outs).find(|o| o.hole);
    add("hole", hole.map(|o| o.t - 0.15));
    let cracked = m.turns.iter().find(|t| !t.floor.cracks.is_empty());
    add("cracked", cracked.map(|t| t.t_end - 0.1));
    let walled = m.turns.iter().find(|t| !t.floor.walls.is_empty());
    add("walls", walled.map(|t| t.t_end - 0.1));
    for t in &m.turns {
        if let TurnPlay::Special { name, .. } = &t.play {
            let name = name.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "");
            add(&format!("special_{name}"), Some(t.t_one + 0.1));
        }
        if let TurnPlay::RoundCard { round, .. } = &t.play {
            add(&format!("round{round}"), Some((t.t_start + t.t_end) / 2.0));
        }
    }
    if let Some(ko) = m.t_ko {
        add("ko", Some(ko + 0.12));
        add(
            "winners",
            Some(((ko / bar).floor() + 1.0) * bar + 1.0).filter(|&t| t < last),
        );
    }
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all
}

/// Calls `job(i)` for every `i` below `n` on every core.
fn on_all_cores(n: usize, job: impl Fn(usize) + Sync) {
    let next = AtomicUsize::new(0);
    let cores = std::thread::available_parallelism().map_or(4, |c| c.get());
    std::thread::scope(|s| {
        for _ in 0..cores {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    if i >= n {
                        return;
                    }
                    job(i);
                }
            });
        }
    });
}

fn write(path: &Path, img: &Rgb8) {
    bf_testdata::write_png_rgb(path, img.w, img.h, &img.data);
}

/// The stills side by side, `across` in a row.
fn sheet(stills: &[Rgb8], across: usize) -> Rgb8 {
    let across = stills.len().min(across);
    let (w, h) = (stills[0].w, stills[0].h);
    let mut out: Rgb8 = Img::new(across * (w + 4), stills.len().div_ceil(across) * (h + 4), 3);
    for (i, still) in stills.iter().enumerate() {
        let (x0, y0) = (i % across * (w + 4), i / across * (h + 4));
        for y in 0..h {
            for x in 0..w {
                out.px_mut(x0 + x, y0 + y).copy_from_slice(still.px(x, y));
            }
        }
    }
    out
}

#[test]
#[ignore = "writes stills to look at: DIVE_LOOK_OUT=dir"]
fn stills() {
    let dir = PathBuf::from(std::env::var_os("DIVE_LOOK_OUT").expect("DIVE_LOOK_OUT: the folder for the stills"));
    std::fs::create_dir_all(&dir).expect("the folder");
    let only = std::env::var("DIVE_LOOK").unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    for fight in fights() {
        let shots: Vec<(String, usize)> = asked(&fight.m)
            .unwrap_or_else(|| moments(&fight.m))
            .into_iter()
            .enumerate()
            .map(|(i, (name, t))| (format!("{}_{i:02}_{name}", fight.name), (t * 30.0).round() as usize))
            .filter(|(name, _)| only.is_empty() || only.iter().any(|o| name.contains(o)))
            .collect();
        if shots.is_empty() {
            continue;
        }
        let drawn: Vec<std::sync::OnceLock<Rgb8>> = shots.iter().map(|_| Default::default()).collect();
        for (name, f) in &shots {
            println!("{:.2} s: {name}", *f as f64 / 30.0);
        }
        on_all_cores(shots.len(), |i| {
            let img = fight.pic.frame(shots[i].1);
            write(&dir.join(format!("{}.png", shots[i].0)), &bf_picture::upscale3(&img));
            drawn[i].set(img).expect("drawn once");
        });
        let all: Vec<Rgb8> = drawn.into_iter().filter_map(|d| d.into_inner()).collect();
        if only.is_empty() {
            write(&dir.join(format!("{}_sheet.png", fight.name)), &sheet(&all, 8));
        }
    }
}

/// A stretch of the video in small stills, so the eye can follow the camera: `DIVE_LOOK_STRIP=turns` writes ten stills a
/// turn over three turns in a row for each fight (`<fight>_turns.png`, a turn a row, 120 x 213 a still; from turn
/// `DIVE_LOOK_TURN`, 2 when it does not say), and `DIVE_LOOK_STRIP=end` the last five seconds before the last bar and that
/// bar, ten a row (`<fight>_end.png`).
#[test]
#[ignore = "writes strips to look at: DIVE_LOOK_OUT=dir DIVE_LOOK_STRIP=turns or end"]
fn strip() {
    let dir = PathBuf::from(std::env::var_os("DIVE_LOOK_OUT").expect("DIVE_LOOK_OUT: the folder for the strips"));
    std::fs::create_dir_all(&dir).expect("the folder");
    let what = std::env::var("DIVE_LOOK_STRIP").unwrap_or_else(|_| "turns".to_string());
    let only = std::env::var("DIVE_LOOK").unwrap_or_default();
    let first = std::env::var("DIVE_LOOK_TURN").ok().and_then(|t| t.parse().ok());
    for fight in fights()
        .iter()
        .filter(|f| only.is_empty() || only.split(',').any(|o| f.name.contains(o)))
    {
        let m = &fight.m;
        let times: Vec<f64> = if what == "end" {
            let from = (f64::from(m.clock.bars) - 1.0) * m.clock.bar - 5.0;
            (0..30)
                .map(|i| from + (VIDEO - 0.04 - from) * f64::from(i) / 29.0)
                .collect()
        } else {
            m.turns
                .iter()
                .filter(|t| t.n >= first.unwrap_or(2))
                .take(3)
                .flat_map(|t| (0..10).map(|i| t.t_start + (t.t_end - t.t_start) * f64::from(i) / 10.0))
                .collect()
        };
        let drawn: Vec<std::sync::OnceLock<Rgb8>> = times.iter().map(|_| Default::default()).collect();
        on_all_cores(times.len(), |i| {
            let still = third(&fight.pic.frame((times[i] * 30.0).round() as usize));
            drawn[i].set(still).expect("drawn once");
        });
        let all: Vec<Rgb8> = drawn.into_iter().filter_map(|d| d.into_inner()).collect();
        write(&dir.join(format!("{}_{what}.png", fight.name)), &sheet(&all, 10));
    }
}

/// `img` at a third of its size, each pixel the mean of nine.
fn third(img: &Rgb8) -> Rgb8 {
    let mut out: Rgb8 = Img::new(img.w / 3, img.h / 3, 3);
    for y in 0..out.h {
        for x in 0..out.w {
            for c in 0..3 {
                let sum: u32 = (0..9).map(|k| u32::from(img.px(3 * x + k % 3, 3 * y + k / 3)[c])).sum();
                out.px_mut(x, y)[c] = (sum / 9) as u8;
            }
        }
    }
    out
}

#[test]
#[ignore = "timings: -- --ignored --nocapture timings"]
fn timings() {
    for fight in fights() {
        let beat = fight.m.clock.bar / 4.0;
        // the wind-ups: the whole stage in the frame, the balls on it, no cards
        let fs: Vec<usize> = fight
            .m
            .turns
            .iter()
            .take(8)
            .map(|t| ((t.t_one - beat) * 30.0) as usize)
            .collect();
        // (the first of each fills the kit's store of ball pictures)
        for &f in &fs {
            fight.pic.frame(f);
        }
        let mut ms: Vec<f64> = fs
            .iter()
            .map(|&f| {
                let t0 = Instant::now();
                fight.pic.frame(f);
                t0.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        ms.sort_by(f64::total_cmp);
        println!(
            "{}: a frame {:.0} ms (median of {}), {:.0} at most",
            fight.name,
            ms[ms.len() / 2],
            ms.len(),
            ms[ms.len() - 1]
        );
    }
}

/// Every moment is inside the video, and each fight has the ones every fight has.
#[test]
fn the_moments_are_in_the_video() {
    for fight in fights() {
        let all = moments(&fight.m);
        assert!(
            all.iter().all(|m| (0.0..VIDEO).contains(&m.1)),
            "{}: {all:?}",
            fight.name
        );
        for name in ["lineup", "windup", "push", "dive", "catch", "ko", "last"] {
            assert!(all.iter().any(|m| m.0 == name), "{}: no {name}", fight.name);
        }
    }
}

/// A strip a dive: from the push to its seat in the crowd, twelve frames in two rows, at a third of the video's size
/// (`<fight>_dive<number>_<way><square>.png`), and one of the first fighter that teeters (`<fight>_teeter<turn>.png`).
/// `DIVE_LOOK=name,name` keeps the strips whose names hold one of the names.
#[test]
#[ignore = "writes strips to look at: DIVE_LOOK_OUT=dir"]
fn dives() {
    const AT: [f64; 12] = [-0.44, -0.34, -0.24, -0.14, -0.04, 0.06, 0.16, 0.32, 0.5, 0.95, 1.5, 3.6];
    let dir = PathBuf::from(std::env::var_os("DIVE_LOOK_OUT").expect("DIVE_LOOK_OUT: the folder for the strips"));
    std::fs::create_dir_all(&dir).expect("the folder");
    let only = std::env::var("DIVE_LOOK").unwrap_or_default();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    for fight in fights() {
        let last = fight.m.stage as i8 - 1;
        let mut strips: Vec<(String, Vec<f64>)> = Vec::new();
        for (i, o) in fight.m.turns.iter().flat_map(|t| &t.outs).enumerate() {
            let way = match o.over {
                _ if o.hole => "hole",
                s if s.r == last => "front",
                s if s.c == 0 || s.c == last => "side",
                _ => "other",
            };
            let name = format!("{}_dive{i}_{way}{}{}", fight.name, o.over.c, o.over.r);
            strips.push((name, AT.iter().map(|at| o.t + at).collect()));
        }
        let edge = fight
            .m
            .turns
            .iter()
            .find(|t| !t.teetering.is_empty() && t.outs.is_empty());
        if let Some(t) = edge {
            let at = (0..12).map(|k| t.t_one - 0.1 + 0.15 * f64::from(k)).collect();
            strips.push((format!("{}_teeter{}", fight.name, t.n), at));
        }
        for (name, at) in strips {
            if !only.is_empty() && !only.iter().any(|k| name.contains(k)) {
                continue;
            }
            let drawn: Vec<std::sync::OnceLock<Rgb8>> = at.iter().map(|_| Default::default()).collect();
            on_all_cores(at.len(), |k| {
                let f = (at[k] * 30.0).round().max(0.0) as usize;
                drawn[k].set(fight.pic.frame(f)).expect("drawn once");
            });
            let all: Vec<Rgb8> = drawn.into_iter().filter_map(|d| d.into_inner()).collect();
            write(&dir.join(format!("{name}.png")), &sheet(&all, 6));
        }
    }
}
