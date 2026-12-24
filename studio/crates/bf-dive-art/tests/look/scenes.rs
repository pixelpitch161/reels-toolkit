//! The scenes of [`super::stage`], drawn and filmed.

use std::io::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::process::{Command, Stdio};

use bf_dive::clock::VIDEO;
use bf_dive::record::Match;
use bf_picture::img::Rgb8;

use super::stage::{Shown, scenes};
use super::{Fight, named, on_all_cores, out, play_of, sheet, smaller, write};

/// The scenes asked for with their fights ([`Shown::fights`]): from the file `DIVE_LOOK_STAGED` names, which another
/// program has written, or played here.
fn played() -> Vec<(Shown, (Match, Option<Match>))> {
    let staged = std::env::var_os("DIVE_LOOK_STAGED").map(|path| {
        let text = std::fs::read_to_string(path).expect("the staged fights");
        serde_json::from_str::<Vec<_>>(&text).expect("fights")
    });
    let all = scenes();
    let fights = staged.unwrap_or_else(|| all.iter().map(Shown::fights).collect());
    all.into_iter().zip(fights).collect()
}

#[test]
#[ignore = "writes contact sheets to look at: DIVE_LOOK_OUT=dir"]
fn moves() {
    let dir = out();
    for (shown, (m, _)) in played() {
        let fight = Fight::new(shown.name.clone(), &shown.file(), m);
        let one = bf_dive::clock::hit_beat(shown.turn);
        let n = ((shown.beats.1 - shown.beats.0) / shown.step + 1e-6).floor() as usize + 1;
        let beats: Vec<f64> = (0..n).map(|i| shown.beats.0 + shown.step * i as f64).collect();
        let stills: Vec<Rgb8> = on_all_cores(n, |i| {
            let t = fight.m.clock.at(one + beats[i]);
            named(play_of(&fight.at(t.min(VIDEO - 0.04))), &format!("{:+.2}", beats[i]))
        });
        // (a bigger picture would be seen smaller)
        let pages = stills.chunks(12).enumerate().map(|(i, some)| {
            let name = match n {
                0..=12 => shown.name.clone(),
                _ => format!("{}_{}", shown.name, i + 1),
            };
            write(&dir.join(format!("{name}.png")), &sheet(some, 4));
            name
        });
        println!("{}", pages.collect::<Vec<_>>().join(", "));
    }
}

/// A page for every file: a row of eight small stills for each of its scenes, from the first beat to the last.
#[test]
#[ignore = "writes pages to look at: DIVE_LOOK_OUT=dir"]
fn pages() {
    const N: usize = 8;
    let mut pages: Vec<(String, Vec<Rgb8>)> = Vec::new();
    for (shown, (m, _)) in played() {
        let fight = Fight::new(shown.name.clone(), &shown.file(), m);
        let one = bf_dive::clock::hit_beat(shown.turn);
        let (from, to) = shown.beats;
        let row = on_all_cores(N, |i| {
            let b = from + (to - from) * i as f64 / (N - 1) as f64;
            // (the one next to the big beat shows the hit)
            let b = if b.abs() < 0.5 * (to - from) / (N - 1) as f64 {
                0.12
            } else {
                b
            };
            let img = fight.at(fight.m.clock.at(one + b).min(VIDEO - 0.04));
            named(smaller(&play_of(&img), 2), &format!("{b:+.1}"))
        });
        match pages.last_mut().filter(|p| p.0 == shown.file) {
            Some(page) => page.1.extend(row),
            None => pages.push((shown.file, row)),
        }
    }
    for (file, stills) in pages {
        write(&out().join(format!("{file}.png")), &sheet(&stills, N));
        println!("{file}: {} scenes", stills.len() / N);
    }
}

#[test]
#[ignore = "writes videos to look at: DIVE_LOOK_OUT=dir"]
fn clips() {
    let dir = out();
    for (shown, (m, louder)) in played() {
        let ff = shown.file();
        let (from, to) = shown.times(&m);
        let wav = dir.join(format!("{}.wav", shown.name));
        let sound = bf_content::build_dive_soundtrack(louder.as_ref().unwrap_or(&m), &ff);
        match sound {
            Ok(sound) => bf_sound::write_wav16(&wav, &sound.master).expect("the sound"),
            Err(e) => println!("{}: silent: {e:?}", shown.name),
        }
        let fight = Fight::new(shown.name.clone(), &ff, m);
        let (first, last) = ((from * 30.0).round() as usize, (to * 30.0).round() as usize);
        let video = dir.join(format!("{}.mp4", shown.name));
        encode(&fight, first..last, &wav, &video);
        // (there is none when the clip is silent)
        let _ = std::fs::remove_file(&wav);
        println!("{}: {} frames", shown.name, last - first);
    }
}

/// Writes the frames `which` of `fight` to `video`, with their stretch of the sound in `wav` if there is that file.
fn encode(fight: &Fight, which: std::ops::Range<usize>, wav: &Path, video: &Path) {
    let mut ffmpeg = Command::new("ffmpeg");
    ffmpeg.args([
        "-y",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        "360x640",
        "-r",
        "30",
    ]);
    ffmpeg.args(["-i", "pipe:0"]);
    if wav.exists() {
        ffmpeg
            .args(["-ss", &format!("{:.5}", which.start as f64 / 30.0)])
            .arg("-i")
            .arg(wav);
        let long = which.len() as f64 / 30.0;
        ffmpeg.args(["-t", &format!("{long:.5}"), "-c:a", "aac", "-b:a", "192k"]);
        ffmpeg.args([
            "-af",
            &format!("afade=in:d=0.02,afade=out:st={:.3}:d=0.08", long - 0.08),
        ]);
    }
    ffmpeg.args([
        "-vf",
        "scale=1080:1920:flags=neighbor",
        "-c:v",
        "libx264",
        "-preset",
        "veryfast",
        "-crf",
        "19",
    ]);
    ffmpeg
        .args(["-pix_fmt", "yuv420p", "-movflags", "+faststart"])
        .arg(video);
    let mut ffmpeg = ffmpeg.stdin(Stdio::piped()).spawn().expect("ffmpeg");
    let mut pipe = ffmpeg.stdin.take().expect("its input");
    let all: Vec<usize> = which.collect();
    for some in all.chunks(32) {
        for img in on_all_cores(some.len(), |i| fight.pic.frame(some[i])) {
            pipe.write_all(&img.data).expect("a frame");
        }
    }
    drop(pipe);
    assert!(ffmpeg.wait().expect("ffmpeg").success(), "{}", video.display());
}

/// Every scene of every file can be played, and drawn on each of its beats.
#[test]
fn every_scene_can_be_drawn() {
    let all = scenes();
    let faults = on_all_cores(all.len(), |i| {
        let (shown, (m, _)) = (&all[i], all[i].fights());
        assert!(m.turns.len() > 1, "{}", shown.name);
        let fight = Fight::new(shown.name.clone(), &shown.file(), m);
        let (from, to) = shown.times(&fight.m);
        let beats = ((to - from) / fight.m.clock.beat() + 1e-6).floor() as usize;
        (0..=beats)
            .map(|b| ((from + b as f64 * fight.m.clock.beat()) * 30.0).round() as usize + 1)
            .filter(|&f| catch_unwind(AssertUnwindSafe(|| fight.pic.rehearse(f))).is_err())
            .map(|f| format!("{}, frame {f}", shown.name))
            .collect::<Vec<_>>()
    });
    let faults = faults.concat();
    assert!(faults.is_empty(), "can't be drawn:\n{}", faults.join("\n"));
}
