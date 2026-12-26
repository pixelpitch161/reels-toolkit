//! The Bar Fight render job end to end (the Bar Fight plan's Task 19): short clips of the sample Bar Fight (three
//! TRUMPETs against three TUBAs, seed 537) encoded for real at 30 and 60 frames a second, and what the job refuses
//! before any work. The whole 61 s video is `bf-cli`'s `bar_fight_whole_render`.
//!
//! Every test writes only under its own folder in Cargo's temporary folder for tests (`CARGO_TARGET_TMPDIR`), named
//! with spaces, a "!" and letters outside ASCII. The clips need ffmpeg: they print a notice and pass when it is not
//! installed. The refusals never reach ffmpeg, so they run with a stand-in that is never started.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};
use std::time::Instant;

use bf_barfight::Match;
use bf_core::fightfile::FightFile;
use bf_export::{
    EncodeSpeed, ExportError, Ffmpeg, FfmpegSource, JobEvent, JobOpts, find_ffmpeg, run_bar_job, run_bar_job_using,
    stage,
};
use bf_testdata::repo_root;

/// Held by every test: the encodes are heavy enough to run one at a time.
static LOCK: Mutex<()> = Mutex::new(());

fn lock() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// The sample Bar Fight and its match: TUBA wins by K.O. on turn 12.
struct Sample {
    ff: FightFile,
    m: Arc<Match>,
}

static SAMPLE: LazyLock<Sample> = LazyLock::new(|| {
    let path = repo_root().join("studio/fights/bar/trumpet_vs_tuba.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let ff = FightFile::parse(&text).expect("the sample parses");
    let m = bf_content::bar_match(&ff, ff.seed.expect("the sample's seed")).expect("the sample's match");
    assert_eq!((m.seed, m.ko_turn), (537, Some(12)), "the sample's match");
    Sample { ff, m: Arc::new(m) }
});

/// A folder of this test's own, removed when dropped (only this folder, made by the test itself).
struct TempRoot(PathBuf);

impl TempRoot {
    fn new(test: &str) -> TempRoot {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "bf-export bar job! Zoë Ångström {test} {}-{n}",
            std::process::id()
        ));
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

/// Whether ffmpeg can be used here; prints a notice when it cannot.
fn have_ffmpeg(test: &str) -> bool {
    match find_ffmpeg() {
        Ok(_) => true,
        Err(e) => {
            println!("{test}: skipped, ffmpeg is not usable here: {e}");
            false
        }
    }
}

/// An ffmpeg that is never started: the refusals come before any encode.
fn never_started() -> Ffmpeg {
    Ffmpeg {
        ffmpeg: PathBuf::from("/no such folder/ffmpeg"),
        ffprobe: PathBuf::from("/no such folder/ffprobe"),
        version: "ffmpeg 0.0".to_string(),
        source: FfmpegSource::Setting,
    }
}

fn opts(root: &Path, frames: Option<std::ops::Range<usize>>, fps: u32) -> JobOpts {
    JobOpts {
        out_root: root.to_path_buf(),
        workers: std::thread::available_parallelism().map_or(4, usize::from).clamp(1, 15),
        frames,
        speed: EncodeSpeed::Best,
        fps,
        rematches: 0,
    }
}

/// The names in a folder, sorted.
fn entries(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

/// `ffprobe -v error <args> <file>` as text.
fn ffprobe(args: &[&str], file: &Path) -> String {
    let probe = find_ffmpeg().expect("ffmpeg").ffprobe;
    let out = Command::new(probe)
        .arg("-v")
        .arg("error")
        .args(args)
        .arg(file)
        .output()
        .expect("ffprobe runs");
    assert!(
        out.status.success(),
        "ffprobe: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("ffprobe prints text")
}

/// Renders the sample's frames `frames` at `fps` and checks the clip as boxing's `clip_is_valid` does: a folder
/// `trumpet_vs_tuba_frames<A>-<B>` holding only its mp4; the stages of a clip in order (no checks before the
/// render), the frames counted up to the last, only the finished file's checks, every one passed, then done;
/// ffprobe's view (h264 1080 x 1920 at `fps`, aac 48 kHz stereo); the first and the last frame keyframes.
fn clip(test: &str, frames: std::ops::Range<usize>, fps: u32) {
    let s = &*SAMPLE;
    let root = TempRoot::new(test);
    let n = frames.len();
    let name = format!("trumpet_vs_tuba_frames{}-{}", frames.start, frames.end);
    let events: Mutex<Vec<JobEvent>> = Mutex::new(Vec::new());
    let t0 = Instant::now();
    let folder = run_bar_job(
        &s.ff,
        Arc::clone(&s.m),
        &opts(&root.0, Some(frames), fps),
        &|e| events.lock().unwrap().push(e),
        &AtomicBool::new(false),
    )
    .unwrap_or_else(|e| panic!("the clip renders: {e}"));
    println!(
        "{test}: a clip of {n} frames at {fps} fps in {:.1} s",
        t0.elapsed().as_secs_f64()
    );
    assert_eq!(folder, root.0.join(&name));
    assert_eq!(entries(&root.0), std::slice::from_ref(&name));
    // a clip holds its mp4 only: no cover, caption or fight file, so the Library never lists it as a video
    assert_eq!(entries(&folder), [format!("{name}.mp4")]);
    let mp4 = folder.join(format!("{name}.mp4"));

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
            JobEvent::Progress { done, total, seconds } => {
                assert!(seconds.is_finite() && *seconds >= 0.0);
                Some((*done, *total))
            }
            _ => None,
        })
        .collect();
    assert_eq!(done, (1..=n).map(|d| (d, n)).collect::<Vec<_>>());
    let checks: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            JobEvent::Check(c) => Some(c),
            _ => None,
        })
        .collect();
    let names: Vec<&str> = checks.iter().map(|c| c.name).collect();
    assert_eq!(names, ["mp4_size", "mp4_streams", "mp4_keyframes", "mp4_length"]);
    for c in &checks {
        assert!(c.pass, "{}: {}", c.name, c.summary);
    }
    assert!(matches!(events.last(), Some(JobEvent::Done(p)) if *p == folder));

    let streams = ffprobe(
        &[
            "-show_entries",
            "stream=codec_type,codec_name,width,height,r_frame_rate,sample_rate,channels,nb_frames",
            "-of",
            "compact=p=0",
        ],
        &mp4,
    );
    let lines: Vec<&str> = streams.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 2, "{streams}");
    assert!(
        lines[0].contains("codec_name=h264")
            && lines[0].contains("codec_type=video")
            && lines[0].contains("width=1080")
            && lines[0].contains("height=1920")
            && lines[0].contains(&format!("r_frame_rate={fps}/1"))
            && lines[0].contains(&format!("nb_frames={n}")),
        "{}",
        lines[0]
    );
    assert!(
        lines[1].contains("codec_name=aac")
            && lines[1].contains("codec_type=audio")
            && lines[1].contains("sample_rate=48000")
            && lines[1].contains("channels=2"),
        "{}",
        lines[1]
    );
    let packets = ffprobe(
        &[
            "-select_streams",
            "v:0",
            "-show_entries",
            "packet=pts,flags",
            "-of",
            "csv=p=0",
        ],
        &mp4,
    );
    let mut keys: Vec<(i64, bool)> = packets
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let (pts, flags) = l.trim().split_once(',').expect("pts,flags");
            (pts.parse().expect("a pts"), flags.starts_with('K'))
        })
        .collect();
    keys.sort();
    assert_eq!(keys.len(), n);
    assert!(keys[0].1 && keys[n - 1].1, "the first and the last frame are keyframes");
}

/// The sample wears the colour designs the desk gives a fight made in the Studio: each fighter's newest.
#[test]
fn the_sample_wears_the_desks_designs() {
    let s = &*SAMPLE;
    let newest = [0, 1].map(|k| bf_content::latest_design(&s.ff.fighters[k]));
    assert_eq!(s.ff.picture.designs, newest);
    assert!(
        newest.iter().all(|&d| d > 0),
        "TRUMPET and TUBA have a design: {newest:?}"
    );
}

/// The brief's clip: frames 0 to 59 of the sample at 30 fps, with the system's ffmpeg.
#[test]
fn bar_job_makes_a_clip() {
    let _guard = lock();
    if !have_ffmpeg("bar_job_makes_a_clip") {
        return;
    }
    clip("bar_job_makes_a_clip", 0..60, 30);
}

/// A clip at 60 fps: the same match drawn twice as often (frame 1476 is 24.60 s at 60), here half a second about the
/// last pop, at 49.05 s.
#[test]
fn bar_job_makes_a_60_fps_clip() {
    let _guard = lock();
    if !have_ffmpeg("bar_job_makes_a_60_fps_clip") {
        return;
    }
    clip("bar_job_makes_a_60_fps_clip", 2940..2970, 60);
}

/// What the job refuses before any work, in one plain sentence each, leaving the output folder empty: a boxing fight
/// file, a fighter Bar Fight has no moves for, a match of another seed than the file's, a match of another pair, a match
/// with no K.O., a frame rate the series does not use, and frames outside the video.
#[test]
fn bar_job_refuses_before_any_work() {
    let _guard = lock();
    let s = &*SAMPLE;
    let root = TempRoot::new("refused");
    let out = root.0.join("out");
    let ffmpeg = never_started();
    let job = |ff: &FightFile, m: Match, frames: Option<std::ops::Range<usize>>, fps: u32| {
        run_bar_job_using(
            &ffmpeg,
            ff,
            Arc::new(m),
            &opts(&out, frames, fps),
            &|e| panic!("no event before the work starts: {e:?}"),
            &AtomicBool::new(false),
        )
        .expect_err("refused")
    };
    let m = (*s.m).clone();

    let mut boxing = s.ff.clone();
    boxing.game = bf_core::fightfile::Game::Boxing;
    let e = job(&boxing, m.clone(), None, 30);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(e.to_string().contains("not a Bar Fight"), "{e}");

    // a new fighter (as the developers' one): Boxing has its moves, Bar Fight not yet
    let mut new = s.ff.clone();
    new.fighters[1] = "TARGET DUMMY".to_string();
    let e = job(&new, m.clone(), None, 30);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(
        e.to_string().contains("TARGET DUMMY has no Bar Fight moves yet."),
        "{e}"
    );

    let other = bf_content::bar_match(&s.ff, 25).expect("the match of seed 25");
    let e = job(&s.ff, other, None, 30);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(
        e.to_string().contains("seed 25") && e.to_string().contains("seed 537"),
        "{e}"
    );

    let mut swapped = s.ff.clone();
    swapped.fighters.reverse();
    let e = job(&swapped, m.clone(), None, 30);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(e.to_string().contains("do not belong together"), "{e}");

    // the sample's first seed that ends with no K.O. (which one it is moves with the fighters' numbers)
    let none = (1..=400)
        .map(|seed| bf_content::bar_match(&s.ff, seed).expect("the match"))
        .find(|m| m.t_ko.is_none())
        .expect("a match of the sample without a K.O. in 400 seeds");
    let mut undecided = s.ff.clone();
    undecided.seed = Some(none.seed);
    let e = job(&undecided, none, None, 30);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(e.to_string().contains("no K.O."), "{e}");

    let e = job(&s.ff, m.clone(), None, 24);
    assert!(matches!(e, ExportError::Content(_)), "{e:?}");
    assert!(e.to_string().contains("30 or 60 frames a second, not 24"), "{e}");

    let e = job(&s.ff, m.clone(), Some(1800..1831), 30);
    assert!(matches!(e, ExportError::Clip(_)), "{e:?}");
    assert!(
        e.to_string().contains("1,830 frames") || e.to_string().contains("1830 frames"),
        "{e}"
    );

    assert!(!out.exists() || entries(&out).is_empty(), "nothing was written");
}
