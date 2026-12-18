//! The Stage Dive render job ([`run_dive_job`]) on a short clip of the squads sample
//! (`studio/fights/dive/flutes_vs_euphoniums.toml`, its own seed), encoded for real with the system ffmpeg. The
//! test prints a notice and passes when ffmpeg is not installed. It writes only under its own folder in Cargo's
//! temporary folder for tests (`CARGO_TARGET_TMPDIR`). The whole 61 s video is `bf-cli`'s e2e
//! `stage_dive_whole_render`.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use bf_core::fightfile::FightFile;
use bf_export::{EncodeSpeed, JobEvent, JobOpts, find_ffmpeg, run_dive_job, stage};
use bf_testdata::repo_root;

/// A folder of this test's own, removed when dropped.
struct TempRoot(PathBuf);

impl TempRoot {
    fn new(test: &str) -> TempRoot {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("bf-export dive job! Zoë {test} {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        TempRoot(root)
    }
}

impl Drop for TempRoot {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn dive_job_makes_a_clip() {
    if let Err(e) = find_ffmpeg() {
        println!("dive_job_makes_a_clip: skipped, ffmpeg is not usable here: {e}");
        return;
    }
    let path = repo_root().join("studio/fights/dive/flutes_vs_euphoniums.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let ff = FightFile::parse(&text).expect("the sample parses");
    let seed = ff.seed.expect("the sample's seed");
    let m = bf_content::dive_match(&ff, seed).expect("a Stage Dive");
    assert!(m.t_ko.is_some(), "seed {seed} has no K.O.");
    let root = TempRoot::new("clip");
    let opts = JobOpts {
        out_root: root.0.clone(),
        workers: std::thread::available_parallelism().map_or(4, usize::from).clamp(1, 15),
        frames: Some(0..60),
        speed: EncodeSpeed::Best,
        fps: 30,
    };
    let events = Mutex::new(Vec::new());
    let t0 = Instant::now();
    let folder = run_dive_job(
        &ff,
        Arc::new(m),
        &opts,
        &|e| events.lock().unwrap().push(e),
        &AtomicBool::new(false),
    )
    .unwrap_or_else(|e| panic!("the clip: {e}"));
    println!("clip of 60 frames: {:.1} s", t0.elapsed().as_secs_f64());

    // a clip's folder holds only its mp4
    let name = "flute_vs_euphonium_frames0-60";
    assert_eq!(folder, root.0.join(name));
    let mut entries: Vec<String> = std::fs::read_dir(&folder)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    assert_eq!(entries, [format!("{name}.mp4")]);
    assert!(std::fs::metadata(folder.join(format!("{name}.mp4"))).unwrap().len() > 64 * 1024);

    // the stages of a clip (no checks before the render), every frame counted, every check of the file passed
    let events = events.into_inner().unwrap();
    let stages: Vec<&str> = events
        .iter()
        .filter_map(|e| match e {
            JobEvent::Stage(s) => Some(*s),
            _ => None,
        })
        .collect();
    assert_eq!(
        stages,
        [
            stage::SOUNDTRACK,
            stage::FRAMES,
            stage::ENCODE,
            stage::VERIFY,
            stage::SAVE
        ]
    );
    let done: Vec<(usize, usize)> = events
        .iter()
        .filter_map(|e| match e {
            JobEvent::Progress { done, total, .. } => Some((*done, *total)),
            _ => None,
        })
        .collect();
    assert_eq!(done, (1..=60).map(|d| (d, 60)).collect::<Vec<_>>());
    let checks: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            JobEvent::Check(c) => Some(c),
            _ => None,
        })
        .collect();
    assert!(!checks.is_empty());
    for c in &checks {
        println!("  {} {}: {}", if c.pass { "ok  " } else { "FAIL" }, c.name, c.summary);
        assert!(c.pass, "{}: {}", c.name, c.summary);
        assert!(c.name.starts_with("mp4_"), "{}", c.name);
    }
    assert!(matches!(events.last(), Some(JobEvent::Done(f)) if *f == folder));
}
