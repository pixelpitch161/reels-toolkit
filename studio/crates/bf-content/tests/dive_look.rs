//! Stage Dive's look: named moments of the four fights in `studio/fights/dive/`, found by rule from the record, and every
//! fighter's four moves, for judging the picture by eye.
//!
//! `DIVE_LOOK_OUT=dir cargo test --release -p bf-content --test dive_look -- --ignored stills` writes the moments there,
//! 1080 x 1920 (`<fight>_<number>_<moment>.png`), with a contact sheet a fight at a third of the size
//! (`<fight>_sheet.png`). `DIVE_LOOK=name,name` keeps the fights and moments whose file names hold one of the names.
//! `DIVE_LOOK_FIGHTS=dir` looks at the fight files in another folder.
//! `DIVE_LOOK_AT=t,t` looks at those times (seconds; `ko+0.3`: after the K.O.) instead of the moments.
//! `moves` writes every fighter's ability and its three specials there, each at four moments: 0.1 s before it strikes, as
//! it strikes, 0.12 s and 0.35 s after. Contact sheets of five rows, the name in each (`moves_<number>.png`);
//! `DIVE_LOOK="FLUTE,HORN"` keeps the moves whose names hold one of its words, and `DIVE_LOOK_AGES="-0.4,0,0.2,0.4"` takes
//! four other moments.
//! `timings` prints how long a frame takes on one thread beside Boxing's.
//! `strip` writes the camera's way through three turns or the end in small stills (`DIVE_LOOK_STRIP`).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};

use bf_core::fightfile::FightFile;
use bf_dive::clock::VIDEO;
use bf_dive::kit::{KITS, Slot, kit};
use bf_dive::play::run;
use bf_dive::record::{Match, Play, What};
use bf_dive::setup::Setup;
use bf_picture::dive::DivePicture;
use bf_picture::img::{Img, Rgb8};

/// A fight of `studio/fights/dive/`: its file's name, its record and its picture.
struct Fight {
    name: String,
    m: Arc<Match>,
    pic: DivePicture,
}

impl Fight {
    fn new(name: String, ff: &FightFile, m: Match) -> Fight {
        let m = Arc::new(m);
        let pic = bf_content::build_dive_picture(m.clone(), ff, 30).expect("the picture");
        Fight { name, m, pic }
    }

    /// The frame at `t` seconds.
    fn at(&self, t: f64) -> Rgb8 {
        self.pic.frame((t * 30.0).round().max(0.0) as usize)
    }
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
            let m = run(&Setup::from_fight_file(&ff, ff.seed.unwrap_or(0)).expect("the set-up"));
            let name = path.file_stem().expect("a name").to_string_lossy().into_owned();
            Fight::new(name, &ff, m)
        })
        .collect()
}

/// The words of the variable `name`, parted by commas.
fn words(name: &str) -> Vec<String> {
    let all = std::env::var(name).unwrap_or_default();
    all.split(',').filter(|s| !s.is_empty()).map(str::to_string).collect()
}

/// Whether `only` keeps `name`: it names nothing, or a part of it.
fn kept(name: &str, only: &[String]) -> bool {
    only.is_empty() || only.iter().any(|o| name.contains(o.as_str()))
}

/// The folder `DIVE_LOOK_OUT` names.
fn out() -> PathBuf {
    let dir = PathBuf::from(std::env::var_os("DIVE_LOOK_OUT").expect("DIVE_LOOK_OUT: the folder for the stills"));
    std::fs::create_dir_all(&dir).expect("the folder");
    dir
}

/// The time `s` says: seconds, or `ko+0.3`.
fn time(m: &Match, s: &str) -> Option<f64> {
    match s.strip_prefix("ko") {
        Some(after) => m.t_ko().map(|k| k + after.parse().unwrap_or(0.0)),
        None => s.parse().ok(),
    }
}

/// The moments worth a look in `m`: a name and a time each, in time order.
fn moments(m: &Match) -> Vec<(String, f64)> {
    let mut all = vec![
        ("lineup".to_string(), 0.6 * m.clock.bar),
        ("last".to_string(), VIDEO - 0.04),
    ];
    let mut add = |name: &str, beat: Option<f64>| all.extend(beat.map(|b| (name.to_string(), m.clock.at(b))));
    let played = || m.turns.iter().filter(|t| matches!(t.play, Play::Move(_)));
    add("windup", played().next().map(|t| t.hit() - 0.6));
    let first = |is: fn(&What) -> bool| m.log.iter().find(|e| is(&e.what)).map(|e| e.beat);
    add("hit", first(|w| matches!(w, What::Hurt { .. })).map(|b| b + 0.15));
    add("sign", first(|w| matches!(w, What::On { .. })).map(|b| b + 1.0));
    add("walls", first(|w| matches!(w, What::Wall { .. })).map(|b| b + 1.0));
    add("hole", first(|w| matches!(w, What::Hole { .. })).map(|b| b + 1.0));
    add("floor", first(|w| matches!(w, What::Lay { .. })).map(|b| b + 1.0));
    add("plant", first(|w| matches!(w, What::Plant { .. })).map(|b| b + 1.0));
    let out = m.outs.first().map(|o| o.beat);
    for (name, after) in [("flight", 0.8), ("caught", 2.0), ("carried", 4.5)] {
        add(name, out.map(|b| b + after));
    }
    let mut named: Vec<&str> = Vec::new();
    for t in m.turns.iter() {
        let kit = kit(&m.fighters[t.who].name).expect("its moves");
        if let Some(name) = t.special().map(|slot| kit.mv(slot).name).filter(|n| !named.contains(n)) {
            named.push(name);
            let name = name.to_lowercase().replace(|c: char| !c.is_ascii_alphanumeric(), "");
            add(&format!("special_{name}"), Some(t.hit() + 0.2));
        }
    }
    if let Some(ko) = m.ko() {
        add("ko", Some(ko.beat + 0.25));
        let last = 4.0 * f64::from(m.clock.bars - 1);
        add("winners", Some(ko.beat + 7.0).filter(|&b| b < last));
    }
    all.sort_by(|a, b| a.1.total_cmp(&b.1));
    all
}

/// `job(i)` for every `i` below `n`, on every core, in their order.
fn on_all_cores<T: Send + Sync>(n: usize, job: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let next = AtomicUsize::new(0);
    let made: Vec<OnceLock<T>> = (0..n).map(|_| OnceLock::new()).collect();
    let cores = std::thread::available_parallelism().map_or(4, |c| c.get());
    std::thread::scope(|s| {
        for _ in 0..cores {
            s.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(place) = made.get(i) else { return };
                    assert!(place.set(job(i)).is_ok(), "made once");
                }
            });
        }
    });
    made.into_iter().filter_map(OnceLock::into_inner).collect()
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
    let (dir, only, asked) = (out(), words("DIVE_LOOK"), words("DIVE_LOOK_AT"));
    for fight in fights() {
        let at: Vec<(String, f64)> = if asked.is_empty() {
            moments(&fight.m)
        } else {
            let times = asked
                .iter()
                .filter_map(|s| Some((format!("at_{s}"), time(&fight.m, s)?)));
            times.collect()
        };
        let shots = at.into_iter().enumerate();
        let shots: Vec<(String, f64)> = shots
            .map(|(i, (name, t))| (format!("{}_{i:02}_{name}", fight.name), t))
            .filter(|(name, _)| kept(name, &only))
            .collect();
        if shots.is_empty() {
            continue;
        }
        let drawn = on_all_cores(shots.len(), |i| {
            let img = fight.at(shots[i].1);
            write(&dir.join(format!("{}.png", shots[i].0)), &bf_picture::upscale3(&img));
            img
        });
        for (name, t) in &shots {
            println!("{t:.2} s: {name}");
        }
        if only.is_empty() {
            write(&dir.join(format!("{}_sheet.png", fight.name)), &sheet(&drawn, 8));
        }
    }
}

/// The fight file of `side` against `foes` at 118 beats a minute.
fn against(side: [&str; 2], foes: [&str; 2]) -> FightFile {
    let base = include_str!("../../../fights/dive/pairs.toml");
    let mut ff = FightFile::parse(base).expect("a fight file");
    let sides = [side, foes].map(|s| s.map(str::to_string).to_vec());
    ff.fighters = sides.iter().map(|s| s[0].clone()).collect();
    ff.dive.kind = "teams".to_string();
    ff.dive.sides = sides.to_vec();
    ff.tempo_bpm = 30.0 * 240.0 / VIDEO;
    ff.music.roles = Default::default();
    ff
}

/// Two of `name` against two TUBAs, or against others where they never play `slot`: see [`played_against`].
fn played(name: &str, slot: Slot) -> Option<(FightFile, Match, f64)> {
    let mut foes = ["TUBA", "TROMBONE", "FLUTE"].into_iter().filter(|&foe| foe != name);
    foes.find_map(|foe| played_against(name, foe, slot))
}

/// Two of `name` against two of `foe`, from the first seed where one of them plays `slot` and that hurts somebody, or plays
/// it at all; and when it strikes, in seconds.
fn played_against(name: &str, foe: &str, slot: Slot) -> Option<(FightFile, Match, f64)> {
    let ff = against([name; 2], [foe; 2]);
    let setup = Setup::from_fight_file(&ff, 0).expect("the set-up");
    let mut any = None;
    for seed in 0..120 {
        let m = run(&setup.with_seed(seed));
        // (over the last bar the line-up comes back)
        let last = f64::from(m.clock.bars) - 1.5;
        let its = (m.turns.iter()).filter(|t| t.side == 0 && t.play == Play::Move(slot) && t.hit() < 4.0 * last);
        let hurts = |sn: u32, me: usize| {
            m.log.iter().any(|e| {
                e.sn == sn
                    && matches!(e.what, What::Hurt { who, by, .. } if by == Some(me) && m.fighters[who].side != 0)
            })
        };
        let its: Vec<(f64, bool)> = its.map(|t| (m.clock.at(t.hit()), hurts(t.sn, t.who))).collect();
        if let Some(&(t, _)) = its.iter().find(|t| t.1) {
            return Some((ff, m, t));
        }
        if let (None, Some(&(t, _))) = (&any, its.first()) {
            any = Some((ff.clone(), m, t));
        }
    }
    any
}

#[test]
#[ignore = "writes contact sheets to look at: DIVE_LOOK_OUT=dir"]
fn moves() {
    let (dir, only) = (out(), words("DIVE_LOOK"));
    let ages: Vec<f64> = words("DIVE_LOOK_AGES").iter().filter_map(|v| v.parse().ok()).collect();
    let ages = <[f64; 4]>::try_from(ages).unwrap_or([-0.1, 0.0, 0.12, 0.35]);
    let slots = [Slot::Ability, Slot::Lv2, Slot::Lv3, Slot::Low];
    let jobs: Vec<(String, &str, Slot)> = (KITS.iter())
        .flat_map(|k| slots.map(|slot| (format!("{}: {}", k.key, k.mv(slot).name), k.key, slot)))
        .filter(|j| kept(&j.0, &only))
        .collect();
    // (five to a sheet, one after the other: a picture is big)
    for (n, page) in jobs.chunks(5).enumerate() {
        let rows = on_all_cores(page.len(), |i| {
            let (words, name, slot) = &page[i];
            let Some((ff, m, t)) = played(name, *slot) else {
                println!("{words}: never played");
                return Vec::new();
            };
            let fight = Fight::new(words.clone(), &ff, m);
            ages.map(|age| named(&fight.at(t + age), words)).to_vec()
        });
        let all: Vec<Rgb8> = rows.into_iter().flatten().collect();
        if !all.is_empty() {
            write(&dir.join(format!("moves_{n:02}.png")), &sheet(&all, 4));
        }
    }
}

/// The part of the frame `img` the play is in, with `words` over it.
fn named(img: &Rgb8, words: &str) -> Rgb8 {
    let mut out: Rgb8 = Img::new(img.w, 400, 3);
    for y in 0..out.h {
        for x in 0..out.w {
            out.px_mut(x, y).copy_from_slice(img.px(x, y + 150));
        }
    }
    let words = bf_picture::font::text_mask(words, 1);
    for y in 0..words.h + 4 {
        for x in 0..(words.w + 4).min(out.w) {
            let on = (2..words.h + 2).contains(&y) && (2..words.w + 2).contains(&x) && words.px(x - 2, y - 2)[0] > 0;
            out.px_mut(x, y).copy_from_slice(&[if on { 255 } else { 0 }; 3]);
        }
    }
    out
}

/// A stretch of the video in small stills, so the eye can follow the camera: `DIVE_LOOK_STRIP=turns` writes ten stills a
/// turn over three turns in a row for each fight (`<fight>_turns.png`, a turn a row, 120 x 213 a still; from turn
/// `DIVE_LOOK_TURN`, 2 when it does not say), and `DIVE_LOOK_STRIP=end` the last five seconds before the last bar and that
/// bar, ten a row (`<fight>_end.png`). `DIVE_LOOK_STRIP=12.5:0.1:20` writes twenty stills from 12.5 s on, 0.1 s apart (`ko+1:0.1:20`:
/// from 1 s after the K.O.; `<fight>_strip.png`).
#[test]
#[ignore = "writes strips to look at: DIVE_LOOK_OUT=dir DIVE_LOOK_STRIP=turns or end"]
fn strip() {
    let (dir, only) = (out(), words("DIVE_LOOK"));
    let what = std::env::var("DIVE_LOOK_STRIP").unwrap_or_else(|_| "turns".to_string());
    let first = std::env::var("DIVE_LOOK_TURN").ok().and_then(|t| t.parse().ok());
    for fight in fights().iter().filter(|f| kept(&f.name, &only)) {
        let clock = &fight.m.clock;
        let own: Vec<&str> = what.split(':').collect();
        let own = <[&str; 3]>::try_from(own).ok();
        let times: Vec<f64> = if let Some([from, step, n]) = own {
            let from = time(&fight.m, from).expect("a time");
            let step: f64 = step.parse().expect("a step");
            let all = (0..n.parse::<u32>().expect("how many")).map(|i| from + step * f64::from(i));
            all.filter(|t| (0.0..VIDEO).contains(t)).collect()
        } else if what == "end" {
            let from = (f64::from(clock.bars) - 1.0) * clock.bar - 5.0;
            let all = (0..30).map(|i| from + (VIDEO - 0.04 - from) * f64::from(i) / 29.0);
            all.collect()
        } else {
            let turns = first.unwrap_or(2)..first.unwrap_or(2) + 3;
            let all = turns.flat_map(|n| (0..10).map(move |i| clock.t_start(n) + 0.1 * f64::from(i) * clock.bar));
            all.collect()
        };
        // (stills asked for by their times keep their size)
        let small = |f: Rgb8| if own.is_some() { f } else { third(&f) };
        let all = on_all_cores(times.len(), |i| small(fight.at(times[i])));
        let name = if own.is_some() { "strip" } else { what.as_str() };
        write(&dir.join(format!("{}_{name}.png", fight.name)), &sheet(&all, 10));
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

/// The processor time this thread has used, milliseconds (other programs on the machine do not count in it).
fn cpu_ms() -> f64 {
    let read = std::fs::read_to_string("/proc/thread-self/schedstat").expect("Linux's count of a thread's time");
    let ns = read.split(' ').next().and_then(|v| v.parse::<f64>().ok());
    ns.expect("nanoseconds") / 1e6
}

/// Boxing's picture of `fights/altosax_vs_tenorsax.toml`, whose frames are the measure.
fn boxing() -> bf_picture::ring::Picture {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fights/altosax_vs_tenorsax.toml");
    let ff = FightFile::parse(&std::fs::read_to_string(path).expect("the file")).expect("a fight file");
    let seed = ff.seed.expect("the file's seed");
    let setup = bf_sim::setup_from(&ff, bf_content::roster(), seed).expect("the set-up");
    let rec = bf_sim::run(&setup, true).expect("the fight");
    bf_content::build_picture(Arc::new(rec), &ff).expect("the picture")
}

/// The budget (the look plan's): over a whole fight a frame costs on average at most 1.3 times a Boxing frame, and none
/// more than twice one. Processor time on one thread, a Boxing frame and a frame of each fight in turn, `DIVE_LOOK_EVERY`
/// frames apart (61 when it does not say); `DIVE_LOOK=name` keeps some fights. The number at a line's end stands for its
/// frames' pixels: it is the same before and after a change that only makes them faster.
#[test]
#[ignore = "timings: -- --ignored --nocapture timings"]
fn timings() {
    let every = std::env::var("DIVE_LOOK_EVERY").ok().and_then(|v| v.parse().ok());
    let (every, only): (usize, _) = (every.unwrap_or(61), words("DIVE_LOOK"));
    let mut fights = fights();
    fights.retain(|f| kept(&f.name, &only));
    let ring = boxing();
    ring.frame(600);
    let mut boxed: Vec<f64> = Vec::new();
    let mut ours: Vec<(Vec<(f64, usize)>, u64)> = vec![(Vec::new(), 0xcbf2_9ce4_8422_2325); fights.len()];
    let timed = |draw: &dyn Fn() -> Rgb8| {
        let t0 = cpu_ms();
        let img = draw();
        (cpu_ms() - t0, img)
    };
    for f in (every / 2..(VIDEO * 30.0) as usize).step_by(every) {
        boxed.push(timed(&|| ring.frame(f)).0);
        for (fight, (ms, pixels)) in fights.iter().zip(&mut ours) {
            let (took, img) = timed(&|| fight.pic.frame(f));
            ms.push((took, f));
            for &v in &img.data {
                *pixels = (*pixels ^ u64::from(v)).wrapping_mul(0x0100_0000_01b3);
            }
        }
    }
    let mean = |ms: &mut dyn Iterator<Item = f64>| ms.sum::<f64>() / boxed.len() as f64;
    let one = mean(&mut boxed.iter().copied());
    let most = boxed.iter().copied().fold(0.0, f64::max);
    println!("Boxing: {one:.1} ms a frame, {most:.1} at most, {} frames", boxed.len());
    for (fight, (ms, pixels)) in fights.iter().zip(&mut ours) {
        let all = mean(&mut ms.iter().map(|m| m.0));
        ms.sort_by(|a, b| b.0.total_cmp(&a.0));
        let worst = ms.iter().take(5).map(|(took, f)| format!("{:.2} at {f}", took / one));
        println!(
            "{}: {all:.1} ms, {:.2} of Boxing's; the slowest {} ({pixels:016x})",
            fight.name,
            all / one,
            worst.collect::<Vec<_>>().join(", ")
        );
        // a calm stretch and the winners' shot as the video draws them, frame after frame, nothing kept from before
        let calm = Some(fight.m.clock.t_hit(2) + 0.5 * fight.m.clock.beat());
        for (what, from) in [("calm", calm), ("the winners", fight.m.t_ko().map(|k| k + 3.0))] {
            let Some(from) = from else { continue };
            let t0 = cpu_ms();
            for k in 0..45 {
                fight.pic.frame((from * 30.0) as usize + k);
            }
            println!("  {what}: {:.2} of Boxing's", (cpu_ms() - t0) / 45.0 / one);
        }
    }
}

/// Every moment is inside the video, and each fight has the ones every fight has.
#[test]
fn the_moments_are_in_the_video() {
    for fight in fights() {
        let all = moments(&fight.m);
        let inside = all.iter().all(|m| (0.0..VIDEO).contains(&m.1));
        assert!(inside, "{}: {all:?}", fight.name);
        for name in ["lineup", "windup", "hit", "flight", "caught", "ko", "last"] {
            assert!(all.iter().any(|m| m.0 == name), "{}: no {name}", fight.name);
        }
    }
}
