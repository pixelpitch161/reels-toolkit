//! The frame budget (the Bar Fight look plan's global constraints): in release, on one thread, a Bar Fight frame costs
//! on average at most twice what a Boxing frame costs on average, and at its slowest at most three times that. It is
//! the budget the look was built to, in the same milliseconds: that was 1.0 and 1.5 times Boxing's mean until 1.30.0
//! took the lens blur, half of its cost, out of Boxing's frame (Bar Fight's never had one).
//!
//! Boxing's frame is `fights/altosax_vs_tenorsax.toml`'s, its picture built as `golden_frames.rs`'s `timings` builds
//! one, measured in the same run; the Bar Fight frames are the sample's (`fights/bar/trumpet_vs_tuba.toml`) and the
//! same fight at cover 1.0 with 4 a side. Every 61st frame of each: 0, 61, 122 and on. Beside each stands what the same
//! frames cost without the fighters' shows, so what the shows cost can be read off.
//!
//! Ignored (it needs release): `cargo test --release -p bf-content --test bar_frame_cost -- --ignored --nocapture`.

use std::sync::Arc;
use std::time::Instant;

use bf_content::{bar_match, build_bar_picture_with, build_picture, roster};
use bf_core::fightfile::FightFile;
use bf_picture::config::FPS;
use bf_picture::img::Rgb8;
use bf_picture::page::strike::Shows;
use bf_shows::build_bar_picture;
use bf_testdata::repo_root;

/// Every this many-th frame is timed.
const EVERY: usize = 61;
/// The most a Bar Fight frame costs on average, and the most the slowest one does, as many times Boxing's mean frame.
const MEAN: f64 = 2.0;
const SLOWEST: f64 = 3.0;

/// The fight file at `rel` (under `studio/fights`).
fn fight_file(rel: &str) -> FightFile {
    let path = repo_root().join("studio/fights").join(rel);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    FightFile::parse(&text).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// A frame cost: the mean and the slowest, in milliseconds, over every [`EVERY`]th frame of `nf`, each drawn by
/// `frame` on this thread (after one frame drawn first and not timed, which makes what a picture makes on first use).
fn cost(nf: usize, frame: impl Fn(usize) -> Rgb8) -> (f64, f64) {
    drop(frame(nf / 3));
    let ms: Vec<f64> = (0..nf)
        .step_by(EVERY)
        .map(|f| {
            let t = Instant::now();
            drop(frame(f));
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let mean = ms.iter().sum::<f64>() / ms.len() as f64;
    (mean, ms.iter().copied().fold(0.0, f64::max))
}

#[test]
#[ignore = "the frame budget needs release: cargo test --release -p bf-content --test bar_frame_cost -- --ignored \
            --nocapture"]
fn bar_frame_cost() {
    // Boxing: the fight of the file's seed, drawn as the render draws it
    let boxing = fight_file("altosax_vs_tenorsax.toml");
    let seed = boxing.seed.expect("the boxing file's seed");
    let setup = bf_sim::setup_from(&boxing, roster(), seed).expect("the boxing set-up");
    let rec = bf_sim::run(&setup, true).expect("the boxing fight");
    let pic = build_picture(Arc::new(rec), &boxing).expect("the boxing picture");
    let (box_mean, box_slowest) = cost(pic.nf(), |f| pic.frame(f));
    println!("Boxing (altosax_vs_tenorsax): mean {box_mean:.1} ms, slowest {box_slowest:.1} ms");
    // Bar Fight: the sample, and the same fight at cover 1.0 with 4 a side
    let sample = fight_file("bar/trumpet_vs_tuba.toml");
    let mut dense = sample.clone();
    dense.bar.cover = 1.0;
    dense.bar.balls = 4;
    let mut over = Vec::new();
    for (what, ff) in [("the sample", &sample), ("cover 1.0, 4 a side", &dense)] {
        let seed = ff.seed.expect("the sample's seed");
        let m = bar_match(ff, seed).unwrap_or_else(|e| panic!("{what}: {e}"));
        let m = Arc::new(m);
        let bare = build_bar_picture_with(m.clone(), ff, FPS, Shows::NONE).unwrap_or_else(|e| panic!("{what}: {e}"));
        let pic = build_bar_picture(m, ff).unwrap_or_else(|e| panic!("{what}: {e}"));
        let say = |with: &str, (mean, slowest): (f64, f64)| {
            println!(
                "Bar Fight ({what}, {with}): mean {mean:.1} ms ({:.2} of Boxing's), slowest {slowest:.1} ms ({:.2} of \
                 Boxing's mean)",
                mean / box_mean,
                slowest / box_mean
            );
            (mean, slowest)
        };
        say("without the shows", cost(bare.nf(), |f| bare.frame(f)));
        let (mean, slowest) = say("with them", cost(pic.nf(), |f| pic.frame(f)));
        if mean > MEAN * box_mean || slowest > SLOWEST * box_mean {
            over.push(format!(
                "{what}: mean {mean:.1} ms (at most {:.1}) and slowest {slowest:.1} ms (at most {:.1}), {MEAN} and \
                 {SLOWEST} times Boxing's mean of {box_mean:.1} ms",
                MEAN * box_mean,
                SLOWEST * box_mean
            ));
        }
    }
    assert!(over.is_empty(), "over the budget: {}", over.join("; "));
}
