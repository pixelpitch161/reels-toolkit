//! The checks of the finished file (`kit/checks.py verify()`): ffprobe's view of it, then the loop checks on the
//! frames and the sound decoded from it, as `reelkit.loopcheck` runs them on an mp4. The kit's flash check of the
//! file is no longer run (the owner, Dec 18, 2026: every frame passes the flash guard on its way to ffmpeg).
//!
//! | Check (`name`) | Passes when |
//! | --- | --- |
//! | `mp4_size` | the file holds at least 64 KiB |
//! | `mp4_streams` | exactly one h264 video stream, 1080 x 1920 at the render's frame rate, and one aac stream, 48 kHz stereo |
//! | `mp4_keyframes` | the first and the last frame shown are keyframes (the loop seam decodes cleanly) |
//! | `mp4_length` | the frames decoded are the frames rendered, and the sound is the whole soundtrack (2,928,640 samples) |
//! | `mp4_loop_picture` | [`crate::checks::loop_picture`] on the decoded last 5 s and first second, with the encoder's own noise allowed for ([`LEAST_ENCODED`]) |
//! | `mp4_loop_audio` | [`crate::checks::loop_audio`] on the decoded sound (mono, 16 bit, as the kit decodes it) |
//!
//! The decoded frames are scaled back to 360 x 640 with `flags=area`, as the kit does. Every name starts with
//! `mp4_`, so a check of the finished file is never taken for the same check before the render. A check that
//! cannot read the file fails with what ffmpeg or ffprobe said.

use std::collections::VecDeque;
use std::ffi::OsStr;
use std::io::Read;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use bf_picture::Rgb8;
use bf_picture::config::{FPS, H, NF, UP, W};
use bf_sound::NA;

use crate::checks::loopcheck::{HEAD_S, LEAST_ENCODED, TAIL_S, loop_picture_at};
use crate::checks::{CheckResult, loop_audio};
use crate::encode::{Ffmpeg, Tail, end, ended, run_tool, spawn};

/// The smallest file that can hold a video.
const MIN_BYTES: u64 = 64 * 1024;

/// How long ffprobe or a sound decode may take.
const PROBE_LIMIT: Duration = Duration::from_secs(120);

/// How long the decode of the frames may take (it takes about 5 s for a whole video on the reference PC).
const DECODE_LIMIT: Duration = Duration::from_secs(600);

/// A flag that is never set, for the calls that cannot be cancelled.
static NEVER: AtomicBool = AtomicBool::new(false);

/// Every check of a finished 61 s video at `mp4`, in the order of the module's table.
pub fn verify_mp4(ff: &Ffmpeg, mp4: &Path) -> Vec<CheckResult> {
    verify_until(ff, mp4, NF, FPS, true, &NEVER).unwrap_or_default()
}

/// The checks of a clip of `nf` frames: those of [`verify_mp4`] but the two loop checks (a clip does not loop).
pub fn verify_clip(ff: &Ffmpeg, mp4: &Path, nf: usize) -> Vec<CheckResult> {
    verify_until(ff, mp4, nf, FPS, false, &NEVER).unwrap_or_default()
}

/// The checks of a file of `nf` frames at `fps` frames a second (`whole`: with the two loop checks); `None` once
/// `cancel` is set (it is looked at while the frames and the sound are decoded, which ffmpeg is then stopped for).
pub(crate) fn verify_until(
    ff: &Ffmpeg,
    mp4: &Path,
    nf: usize,
    fps: u32,
    whole: bool,
    cancel: &AtomicBool,
) -> Option<Vec<CheckResult>> {
    let mut out = vec![size(mp4)];
    out.push(streams(ff, mp4, fps));
    out.push(keyframes(ff, mp4, nf));
    let picture = decode_picture(ff, mp4, fps, cancel, DECODE_LIMIT);
    let sound = decode_sound(ff, mp4, cancel);
    if cancel.load(Ordering::SeqCst) {
        return None;
    }
    out.push(length(&picture, &sound, nf, fps));
    if whole {
        out.push(match &picture {
            Ok(p) => loop_picture(p, fps),
            Err(why) => unreadable("mp4_loop_picture", "Loop point of the finished video (picture)", why),
        });
        out.push(match &sound {
            Ok(x) => renamed("mp4_loop_audio", loop_audio(x)),
            Err(why) => unreadable("mp4_loop_audio", "Loop point of the finished video (sound)", why),
        });
    }
    Some(out)
}

fn renamed(name: &'static str, mut r: CheckResult) -> CheckResult {
    r.name = name;
    r
}

/// The failed result of a check that could not read the file.
fn unreadable(name: &'static str, title: &str, why: &str) -> CheckResult {
    CheckResult::failed(
        name,
        format!("{title}: the finished file could not be read ({why}), so this was not checked."),
    )
}

// ---------------------------------------------------------------- ffprobe's view
fn size(mp4: &Path) -> CheckResult {
    const TITLE: &str = "Size of the finished video";
    match std::fs::metadata(mp4) {
        Ok(m) if m.len() >= MIN_BYTES => CheckResult::new(
            "mp4_size",
            true,
            format!("{TITLE}: the file holds {:.1} MB.", m.len() as f64 / 1e6),
            &[("bytes", m.len() as f64)],
        ),
        Ok(m) => CheckResult::new(
            "mp4_size",
            false,
            format!(
                "{TITLE}: the file holds only {} bytes, too little for a video.",
                m.len()
            ),
            &[("bytes", m.len() as f64)],
        ),
        Err(e) => unreadable("mp4_size", TITLE, &e.to_string()),
    }
}

/// `ffprobe -v error <args> <mp4>`'s output.
fn ffprobe(ff: &Ffmpeg, args: &[&str], mp4: &Path) -> Result<String, String> {
    let mut all: Vec<&OsStr> = vec!["-v".as_ref(), "error".as_ref()];
    all.extend(args.iter().map(OsStr::new));
    all.push(mp4.as_os_str());
    let ran = run_tool(&ff.ffprobe, &all, PROBE_LIMIT, &NEVER).map_err(|why| format!("ffprobe: {why}"))?;
    if !ran.status.success() {
        return Err(format!("ffprobe: {}", ran.said()));
    }
    Ok(String::from_utf8_lossy(&ran.stdout).into_owned())
}

/// The fields of one `-of compact=p=0` line: `key=value|key=value`.
fn fields(line: &str) -> Vec<(&str, &str)> {
    line.trim().split('|').filter_map(|kv| kv.split_once('=')).collect()
}

const STREAMS: &str = "Streams of the finished video";

fn streams(ff: &Ffmpeg, mp4: &Path, fps: u32) -> CheckResult {
    let text = match ffprobe(
        ff,
        &[
            "-show_entries",
            "stream=codec_type,codec_name,width,height,r_frame_rate,sample_rate,channels",
            "-of",
            "compact=p=0",
        ],
        mp4,
    ) {
        Ok(t) => t,
        Err(why) => return unreadable("mp4_streams", STREAMS, &why),
    };
    judge_streams(&text, fps)
}

/// The streams check over what ffprobe said of each stream, a line each.
fn judge_streams(text: &str, fps: u32) -> CheckResult {
    const TITLE: &str = STREAMS;
    let lines: Vec<Vec<(&str, &str)>> = text.lines().filter(|l| !l.trim().is_empty()).map(fields).collect();
    let get = |s: &[(&str, &str)], k: &str| s.iter().find(|(key, _)| *key == k).map(|(_, v)| v.to_string());
    let of = |kind: &str| {
        lines
            .iter()
            .filter(|s| get(s, "codec_type").as_deref() == Some(kind))
            .collect::<Vec<_>>()
    };
    let (video, audio) = (of("video"), of("audio"));
    let size = format!("{}", W * UP);
    let height = format!("{}", H * UP);
    let rate = format!("{fps}/1");
    let mut wrong = Vec::new();
    if lines.len() != 2 || video.len() != 1 || audio.len() != 1 {
        wrong.push(format!(
            "it holds {} video and {} sound streams of {} where one of each is wanted",
            video.len(),
            audio.len(),
            lines.len()
        ));
    }
    if let Some(v) = video.first() {
        let want = [
            ("codec_name", "h264"),
            ("width", size.as_str()),
            ("height", height.as_str()),
            ("r_frame_rate", rate.as_str()),
        ];
        for (k, w) in want {
            let got = get(v, k).unwrap_or_default();
            if got != w {
                wrong.push(format!("the video's {k} is \"{got}\" where {w} is wanted"));
            }
        }
    }
    if let Some(a) = audio.first() {
        for (k, w) in [("codec_name", "aac"), ("sample_rate", "48000"), ("channels", "2")] {
            let got = get(a, k).unwrap_or_default();
            if got != w {
                wrong.push(format!("the sound's {k} is \"{got}\" where {w} is wanted"));
            }
        }
    }
    if wrong.is_empty() {
        CheckResult::new(
            "mp4_streams",
            true,
            format!("{TITLE}: h264 video at {size} x {height}, {fps} fps, and aac sound at 48 kHz in stereo."),
            &[("streams", lines.len() as f64)],
        )
    } else {
        CheckResult::new(
            "mp4_streams",
            false,
            format!("{TITLE}: {}; check that ffmpeg is a full build.", wrong.join("; ")),
            &[("streams", lines.len() as f64)],
        )
    }
}

fn keyframes(ff: &Ffmpeg, mp4: &Path, nf: usize) -> CheckResult {
    const TITLE: &str = "Keyframes of the finished video";
    let text = match ffprobe(
        ff,
        &[
            "-select_streams",
            "v:0",
            "-show_entries",
            "packet=pts,flags",
            "-of",
            "csv=p=0",
        ],
        mp4,
    ) {
        Ok(t) => t,
        Err(why) => return unreadable("mp4_keyframes", TITLE, &why),
    };
    // the packets come in decoding order; the frames are shown in the order of their pts
    let mut frames: Vec<(i64, bool)> = text
        .lines()
        .filter_map(|l| {
            let (pts, flags) = l.trim().split_once(',')?;
            Some((pts.trim().parse().ok()?, flags.trim().starts_with('K')))
        })
        .collect();
    frames.sort_unstable();
    let keys = frames.iter().filter(|f| f.1).count();
    let numbers = [("packets", frames.len() as f64), ("keyframes", keys as f64)];
    match (frames.first(), frames.last()) {
        (Some(first), Some(last)) if first.1 && last.1 && frames.len() == nf => CheckResult::new(
            "mp4_keyframes",
            true,
            format!("{TITLE}: the first and the last of the {nf} frames are keyframes, so the loop seam is clean."),
            &numbers,
        ),
        _ => CheckResult::new(
            "mp4_keyframes",
            false,
            format!(
                "{TITLE}: of {} frames ({nf} were rendered) the first or the last is not a keyframe, so the loop \
                 seam may not be clean.",
                frames.len()
            ),
            &numbers,
        ),
    }
}

// ---------------------------------------------------------------- the decoded frames and sound
/// What the frames decoded from a file gave.
struct Picture {
    frames: usize,
    head: Vec<Rgb8>,
    tail: VecDeque<Rgb8>,
}

/// Decodes every frame at 360 x 640 (`scale=360:640:flags=area`, as `reelkit.flashcheck` does), streaming:
/// the first second and the last 5 s are kept for the loop check.
///
/// A watchdog thread ends ffmpeg once `cancel` is set or after `limit`, so a hung ffmpeg cannot hang the job.
fn decode_picture(ff: &Ffmpeg, mp4: &Path, fps: u32, cancel: &AtomicBool, limit: Duration) -> Result<Picture, String> {
    let scale = format!("scale={W}:{H}:flags=area");
    let args: [&OsStr; 11] = [
        "-v".as_ref(),
        "error".as_ref(),
        "-i".as_ref(),
        mp4.as_os_str(),
        "-vf".as_ref(),
        scale.as_ref(),
        "-f".as_ref(),
        "rawvideo".as_ref(),
        "-pix_fmt".as_ref(),
        "rgb24".as_ref(),
        "-".as_ref(),
    ];
    let mut child = spawn(&ff.ffmpeg, &args, Stdio::null()).map_err(|e| format!("ffmpeg could not be started: {e}"))?;
    let tail_lines = Tail::read(child.stderr.take().expect("piped"));
    let mut out = child.stdout.take().expect("piped");
    let child = Arc::new(Mutex::new(child));
    let finished = AtomicBool::new(false);
    let timed_out = AtomicBool::new(false);
    let nh = (HEAD_S * f64::from(fps)) as usize;
    let nt = (TAIL_S * f64::from(fps)) as usize;
    let mut head = Vec::new();
    let mut tail = VecDeque::new();
    let mut frames = 0usize;
    let mut buf = vec![0u8; W * H * 3];
    let read = std::thread::scope(|s| {
        s.spawn(|| {
            let t0 = Instant::now();
            while !finished.load(Ordering::SeqCst) {
                let over = t0.elapsed() > limit;
                if over || cancel.load(Ordering::SeqCst) {
                    timed_out.store(over, Ordering::SeqCst);
                    let _ = child.lock().unwrap_or_else(|e| e.into_inner()).kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(20));
            }
        });
        let read = loop {
            match read_full(&mut out, &mut buf) {
                Ok(0) => break Ok(()),
                Ok(n) if n == buf.len() => {
                    let img = Rgb8::from_vec(W, H, 3, buf.clone());
                    if frames < nh {
                        head.push(img.clone());
                    }
                    tail.push_back(img);
                    if tail.len() > nt {
                        tail.pop_front();
                    }
                    frames += 1;
                }
                Ok(n) => break Err(format!("the last frame was cut short at {n} bytes")),
                Err(e) => break Err(format!("reading ffmpeg's frames failed: {e}")),
            }
        };
        finished.store(true, Ordering::SeqCst);
        read
    });
    drop(out);
    let status = end(&mut child.lock().unwrap_or_else(|e| e.into_inner()));
    let lines = tail_lines.finish();
    if timed_out.load(Ordering::SeqCst) {
        return Err(format!(
            "ffmpeg did not finish decoding it within {} s",
            limit.as_secs()
        ));
    }
    if cancel.load(Ordering::SeqCst) {
        return Err("the decode was stopped because the render was cancelled".to_string());
    }
    read?;
    match status {
        Some(s) if s.success() => {}
        Some(s) => return Err(format!("ffmpeg could not decode it: {}", ended(&s, &lines))),
        None => return Err("ffmpeg could not be waited for".to_string()),
    }
    Ok(Picture { frames, head, tail })
}

/// Reads until `buf` is full or the stream ends; the bytes read.
fn read_full(r: &mut impl Read, buf: &mut [u8]) -> std::io::Result<usize> {
    let mut n = 0;
    while n < buf.len() {
        match r.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(n)
}

/// The sound as `reelkit.loopcheck` decodes it from an mp4 (`-vn -ac 1 -ar 48000`, 16 bit, divided by 32,768),
/// as two equal channels.
fn decode_sound(ff: &Ffmpeg, mp4: &Path, cancel: &AtomicBool) -> Result<Vec<[f64; 2]>, String> {
    let args: [&OsStr; 14] = [
        "-v".as_ref(),
        "error".as_ref(),
        "-i".as_ref(),
        mp4.as_os_str(),
        "-vn".as_ref(),
        "-ac".as_ref(),
        "1".as_ref(),
        "-ar".as_ref(),
        "48000".as_ref(),
        "-f".as_ref(),
        "s16le".as_ref(),
        "-acodec".as_ref(),
        "pcm_s16le".as_ref(),
        "-".as_ref(),
    ];
    let ran = run_tool(&ff.ffmpeg, &args, PROBE_LIMIT, cancel).map_err(|why| format!("ffmpeg: {why}"))?;
    if !ran.status.success() {
        return Err(format!("ffmpeg could not decode its sound: {}", ran.said()));
    }
    Ok(ran
        .stdout
        .as_chunks::<2>()
        .0
        .iter()
        .map(|b| {
            let m = f64::from(i16::from_le_bytes(*b)) / 32768.0;
            [m, m]
        })
        .collect())
}

/// The picture's loop check on what was decoded of a finished video at `fps`: what the encoder does to a picture that
/// stands still over the loop is no jump ([`LEAST_ENCODED`]).
fn loop_picture(p: &Picture, fps: u32) -> CheckResult {
    let tail: Vec<Rgb8> = p.tail.iter().cloned().collect();
    let r = loop_picture_at(&tail, &p.head, fps as usize, LEAST_ENCODED);
    renamed("mp4_loop_picture", r)
}

fn length(
    picture: &Result<Picture, String>,
    sound: &Result<Vec<[f64; 2]>, String>,
    nf: usize,
    fps: u32,
) -> CheckResult {
    const TITLE: &str = "Length of the finished video";
    let (frames, samples) = match (picture, sound) {
        (Ok(p), Ok(x)) => (p.frames, x.len()),
        (Err(why), _) | (_, Err(why)) => return unreadable("mp4_length", TITLE, why),
    };
    let numbers = [("frames", frames as f64), ("samples", samples as f64)];
    let secs = |n: usize| n as f64 / 48_000.0;
    if frames == nf && samples == NA {
        CheckResult::new(
            "mp4_length",
            true,
            format!(
                "{TITLE}: {frames} frames ({:.2} s) and {:.3} s of sound, the whole soundtrack.",
                frames as f64 / f64::from(fps),
                secs(samples)
            ),
            &numbers,
        )
    } else {
        CheckResult::new(
            "mp4_length",
            false,
            format!(
                "{TITLE}: it holds {frames} frames and {:.3} s of sound where {nf} frames and {:.3} s were made.",
                secs(samples),
                secs(NA)
            ),
            &numbers,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What ffprobe says of a finished video of `rate` frames a second.
    fn said(rate: u32) -> String {
        format!(
            "codec_name=h264|codec_type=video|width=1080|height=1920|r_frame_rate={rate}/1\n\
             codec_name=aac|codec_type=audio|r_frame_rate=0/0|sample_rate=48000|channels=2\n"
        )
    }

    #[test]
    fn the_streams_line_names_the_videos_own_frame_rate() {
        for fps in [30, 60] {
            let r = judge_streams(&said(fps), fps);
            assert!(r.pass, "{}", r.summary);
            assert_eq!(
                r.summary,
                format!(
                    "Streams of the finished video: h264 video at 1080 x 1920, {fps} fps, and aac sound at 48 kHz in \
                     stereo."
                )
            );
        }
        let r = judge_streams(&said(30), 60);
        assert!(!r.pass);
        assert!(
            r.summary.contains("r_frame_rate is \"30/1\" where 60/1 is wanted"),
            "{}",
            r.summary
        );
    }

    /// No check stops a render: a failed one is noted and the video is saved all the same (`checks::never_stop`
    /// says so after these words), so none of them may say that it was not saved.
    #[test]
    fn a_failed_check_never_says_the_video_was_not_saved() {
        let dir = std::env::temp_dir().join(format!("bf-probe-words-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let small = dir.join("small.mp4");
        std::fs::write(&small, b"too small").expect("a file");
        let picture = Ok(Picture {
            frames: 1,
            head: Vec::new(),
            tail: VecDeque::new(),
        });
        let failed = [
            size(&small),
            size(&dir.join("missing.mp4")),
            judge_streams("", 30),
            length(&picture, &Ok(vec![[0.0; 2]; 10]), 1830, 30),
            length(&picture, &Err("it stopped".to_string()), 1830, 30),
        ];
        std::fs::remove_dir_all(&dir).expect("gone again");
        for r in failed {
            assert!(!r.pass, "{}", r.summary);
            for words in ["not saved", "render it again"] {
                assert!(!r.summary.contains(words), "{}: {}", r.name, r.summary);
            }
        }
    }

    /// What is decoded of a finished video at `fps` whose end and start hold one still picture, the end `jump` levels
    /// brighter: the encoder has every fortieth sample a level off, others in each frame, and the end's samples off the
    /// start's by `noise` levels on average, to either side.
    fn still(fps: u32, noise: f64, jump: f64) -> Picture {
        let frame = |f: u32, end: bool| {
            let sample = |i: u32| {
                let flickers = f64::from(u8::from(i % 40 == f % 40));
                // 3 levels off, as often as makes the average, spread over the picture
                let off = match i * 7919 % 10_000 {
                    k if f64::from(k) >= noise / 3.0 * 10_000.0 => 0.0,
                    k => 6.0 * f64::from(k % 2) - 3.0,
                };
                (120.0 + flickers + if end { off + jump } else { 0.0 }) as u8
            };
            Rgb8::from_vec(40, 40, 3, (0..40 * 40 * 3).map(sample).collect())
        };
        Picture {
            frames: 61 * fps as usize,
            head: (0..fps).map(|f| frame(f, false)).collect(),
            tail: (0..5 * fps).map(|f| frame(f, true)).collect(),
        }
    }

    #[test]
    fn a_still_ending_passes_the_loop_check_and_a_jump_does_not() {
        // a Bar Fight ends on a card that all but stands still, so what the encoder leaves over the loop is many times
        // what changes from frame to frame. As much as it leaves of the sample (1.1 levels at 30 frames a second, 1.26
        // at 60) is no jump; a real one of 3 levels is
        for (fps, noise) in [(30, 1.1), (60, 1.26)] {
            let r = loop_picture(&still(fps, noise, 0.0), fps);
            assert!((r.numbers["seam"] - noise).abs() < 0.06, "at {fps}: {:?}", r.numbers);
            assert!(r.pass && r.name == "mp4_loop_picture", "at {fps}: {}", r.summary);
            let r = loop_picture(&still(fps, noise, 3.0), fps);
            assert!(
                !r.pass && r.summary.contains("from the last frame to the first"),
                "at {fps}: {} {:?}",
                r.summary,
                r.numbers
            );
        }
    }

    #[test]
    fn compact_lines_are_split() {
        assert_eq!(
            fields("codec_name=h264|width=1080\r\n"),
            [("codec_name", "h264"), ("width", "1080")]
        );
    }
}
