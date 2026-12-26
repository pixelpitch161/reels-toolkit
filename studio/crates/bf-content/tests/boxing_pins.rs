//! Boxing's frames, pinned: the SHA-256 of the bytes and of the draw log of ten frames of each of ten pictures, so
//! a change that moves a piece of the ring's drawing out of `ring` (the Boxing look kit's lifts) is seen to draw the
//! very same frames.
//!
//! The pictures: the example episode (FLUTE against TROMBONE) in the original arena, the Main Event, the ice rink and
//! the Neon Grid, each plain and bold (the bold effects with the hit effects and every opening hook, so the crowd's
//! signs, ducks and final stretch are drawn); the rework fight of `bf-export`'s `rework_picture` test in the original
//! arena; and the episode's stored recording doubled to 60 fps ([`at_60`]) in the original arena. The frames are
//! picked by rule from each show's times, so they are the same on any PC: the count-in (+ 1/60 s, so the 60 fps
//! picture's frame is not the 30 fps one's), the first exchange, 0.1 s after the heaviest hit, the deepest duck of the
//! bold crowd (F25), half a bar before the K.O. (inside the final stretch, F30), the K.O., 0.5 s into the shatter, the
//! victory (K.O. + 3 s), the glide home and the last frame.
//!
//! `BOXING_PINS_WRITE=1` writes `tests/data/boxing_pins.json`; otherwise the test compares against it and lists
//! every frame that differs. The pins were written at `d12d6bd7` itself, the build branch just before Bar Fight was
//! joined to it (1.31.0 with the Voice, no lens blur), with this test copied into a checkout of it, in the Linux
//! container. The pins before them (`bd481cf7`, with the blur) also held on the joined tree with `LENS_BLUR` on.
//! The Main Event's twenty were written again on 2026-12-24, when it got its new look (The entrance): the build branch
//! without Bar Fight (`b6940d635`) draws the very same.
//! Eighteen of them (all but the last frame's, which is the card) once more that day: the round board behind the ring
//! ends at the walkways, and the beams over the ring have no dots.
//!
//! The 60 fps picture was at first the episode's fight simulated live at 60 fps. The fight engine's last bits depend
//! on the platform's maths library, so that fight went another way on Windows (its K.O. frame 3001, on Linux 2911)
//! and its pins held on Linux only. It is now made from the stored recording with sums and halvings alone, the same
//! on every platform. All ten live 60 fps frames still matched their pins, with the other ninety, on the look kit's
//! code (all its lifts in) just before the change.

mod common;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_content::build_picture;
use bf_core::event::Value;
use bf_core::fightfile::{FightFile, Opening};
use bf_core::py::round_half_even;
use bf_core::recording::{Array, Recording};
use bf_picture::bold::arena_fx::ArenaFx;
use bf_picture::config::{H, W};
use bf_picture::ring::{Picture, PictureCtx};
use bf_sim::Setup;
use bf_testdata::repo_root;
use sha2::{Digest, Sha256};

/// The pins file, under this crate.
const PINS: &str = "tests/data/boxing_pins.json";

/// The threads the frames are drawn on.
const THREADS: usize = 8;

/// The venues the episode is drawn in.
const VENUES: [&str; 4] = ["original", "main_event", "ice_rink", "neon_grid"];

/// A fight file read from `studio/fights`.
fn fight_file(name: &str) -> FightFile {
    let path = repo_root().join("studio/fights").join(name);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    FightFile::parse(&text).expect("the fight file parses")
}

/// The bold effects with the hit effects and every opening hook on.
fn bold(ff: &mut FightFile) {
    ff.picture.effects = "bold".into();
    ff.picture.hit_fx = true;
    ff.picture.opening = Some(Opening {
        together: true,
        question: true,
        requested_by: vec!["pin_requester".into(), "second_fan".into()],
        comment: "who wins this one".into(),
        pick: Some(ff.fighters[0].clone()),
        count: 12,
        teams: Some(["WOODWINDS".into(), "BRASS".into()]),
        records: Some(vec![[3, 1], [2, 2]]),
    });
}

/// The rework fight of `bf-export/tests/rework_picture.rs`: TRUMPET against TROMBONE in the bold look under the
/// rework rules, the first seed with a K.O. and a tell.
fn rework() -> (FightFile, Recording) {
    let mut ff = fight_file("trumpet_vs_trombone.toml");
    ff.picture.effects = "bold".into();
    ff.pair_rules.insert("rework".into(), Value::Int(1));
    let base = bf_sim::setup_from(&ff, bf_content::roster(), 0).expect("a set-up");
    let rec = (1..40)
        .map(|seed| bf_sim::run(&Setup { seed, ..base.clone() }, true).expect("the fight runs"))
        .find(|rec| rec.t_ko.is_some() && rec.events.iter().any(|e| e.kind == "tell"))
        .expect("a seed with a K.O. and a tell");
    (ff, rec)
}

/// The rows of a per-frame array (`n` frames, one after another) doubled: frame `2k` is the stored frame `k`, frame
/// `2k + 1` is `between` of the numbers of `k` and `k + 1` (the last frame's next is itself).
fn doubled<T: Copy>(n: usize, data: &[T], between: impl Fn(T, T) -> T) -> Vec<T> {
    let row = data.len() / n;
    let mut out = Vec::with_capacity(2 * data.len());
    for k in 0..n {
        let next = (k + 1).min(n - 1);
        let (a, b) = (&data[k * row..(k + 1) * row], &data[next * row..(next + 1) * row]);
        out.extend_from_slice(a);
        out.extend(a.iter().zip(b).map(|(&x, &y)| between(x, y)));
    }
    out
}

/// The episode's stored recording doubled to 60 fps: every per-frame array twice as long, a frame between two stored
/// ones halfway between them for the balls' positions (`P`) and a repeat of the one before for everything else
/// (flags, angles and ragged lists have no midpoint). No simulation, and only sums and halvings, so it is the same
/// recording on every platform.
fn at_60() -> (FightFile, Recording) {
    let ep = &*common::EPISODE;
    let mut rec = ep.rec.clone();
    assert_eq!(rec.fps, 30, "the stored episode is recorded at 30 fps");
    rec.fps = 60;
    // the first frame as every recording has it, `round(t_fight * fps)`: 215, not twice the stored 108 (107.6 rounded)
    rec.f0 = round_half_even(ep.ff.grid().t_fight * 60.0) as usize;
    let rule = rec.rules.insert("FPS".into(), Value::Int(60));
    assert_eq!(rule, Some(Value::Int(30)), "the rule that holds the frame rate");
    for (key, array) in &mut rec.arrays {
        match array {
            Array::F64 { shape, data } => {
                *data = if key == "P" {
                    doubled(shape[0], data, |a, b| (a + b) / 2.0)
                } else {
                    doubled(shape[0], data, |a, _| a)
                };
                shape[0] *= 2;
            }
            Array::I64 { shape, data } => {
                *data = doubled(shape[0], data, |a, _| a);
                shape[0] *= 2;
            }
            Array::Nested(Value::List(frames)) => {
                *frames = frames.iter().flat_map(|f| [f.clone(), f.clone()]).collect();
            }
            Array::Nested(_) => panic!("{key} is not a list of frames"),
        }
    }
    (ep.ff.clone(), rec)
}

/// The ten pictures, by name.
fn pictures() -> Vec<(String, Picture)> {
    let ep = &*common::EPISODE;
    let mut out = Vec::new();
    for venue in VENUES {
        for plain in [true, false] {
            let mut ff = ep.ff.clone();
            ff.picture.venue = venue.into();
            if !plain {
                bold(&mut ff);
            }
            let pic = build_picture(Arc::new(ep.rec.clone()), &ff).expect("the episode's picture builds");
            out.push((format!("episode {venue} {}", if plain { "plain" } else { "bold" }), pic));
        }
    }
    let (ff, rec) = rework();
    out.push((
        "rework original".into(),
        build_picture(Arc::new(rec), &ff).expect("the rework picture builds"),
    ));
    let (ff, rec) = at_60();
    out.push((
        "episode 60fps original".into(),
        build_picture(Arc::new(rec), &ff).expect("the 60 fps picture builds"),
    ));
    out
}

/// The frames each picture pins.
const FRAMES: usize = 10;

/// The deepest duck of the crowd's front rows (F25, `ArenaFx::duck` as the arena draws it) from when FIGHT! is off
/// the balls to the K.O., over the people whose head is on screen: `(time, how far)`, the first on ties. Worked out
/// with the `ArenaFx` the bold hit effects build from this show (`ArenaFx::new`), so a plain picture pins the same
/// moment as its bold twin; in a plain picture the crowd does not duck.
fn deepest_duck(p: &PictureCtx) -> (f64, f64) {
    let afx = ArenaFx::new(p);
    let fps = f64::from(p.show.grid.fps);
    let mut best = (afx.t_show, 0.0);
    let mut f = (afx.t_show * fps).ceil() as usize;
    loop {
        let t = f as f64 / fps;
        if t >= afx.t_ko {
            break;
        }
        let fs = [p.fighter(0, t), p.fighter(1, t)];
        let balls: [Option<[f64; 2]>; 2] = std::array::from_fn(|k| fs[k].vis.then_some(fs[k].p));
        let cam = p.camera(t);
        for q in &p.scene.crowd {
            let head = [q.p[0], q.p[1] + 0.55 * q.ht, q.p[2]];
            let (x, y) = cam.wp(&[head])[0];
            let on_screen = cam.depth(&[head])[0] > 0.0 && (0.0..W as f64).contains(&x) && (0.0..H as f64).contains(&y);
            let d = afx.duck(q.row, q.p, &balls, t);
            if on_screen && d > best.1 {
                best = (t, d);
            }
        }
        f += 1;
    }
    best
}

/// The [`FRAMES`] frames of a picture, by name, picked from its show's times.
fn frames(pic: &Picture) -> Vec<(&'static str, usize)> {
    let p = pic.ctx();
    let g = &p.show.grid;
    let fps = f64::from(g.fps);
    let at = |t: f64| ((t * fps) as usize).min(pic.nf() - 1);
    let hits: Vec<_> = p.rec.events.iter().filter(|e| e.kind == "hit").collect();
    let first = hits.first().expect("a hit").t;
    let mut heaviest = hits[0];
    for e in &hits {
        if e.f(4) > heaviest.f(4) {
            heaviest = e;
        }
    }
    vec![
        ("count-in", at(g.count[1].0 + 1.0 / 60.0)),
        ("first exchange", at(first + 0.05)),
        ("heaviest hit", at(heaviest.t + 0.1)),
        ("duck", at(deepest_duck(p).0)),
        ("final stretch", at(p.t_ko - 0.5 * g.bar)),
        ("K.O.", at(p.t_ko)),
        ("shatter", at(p.t_hs + 0.5)),
        ("victory", at(p.t_ko + 3.0)),
        ("glide home", at(g.t_glide + 0.5 * g.bar)),
        ("last", pic.nf() - 1),
    ]
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `{picture: {"<name> <frame>": [frame sha, log sha]}}`.
type Pins = BTreeMap<String, BTreeMap<String, [String; 2]>>;

/// Every pin of `pics`, drawn on [`THREADS`] threads.
fn draw_pins(pics: &[(String, Picture)]) -> Pins {
    let jobs: Vec<(usize, &'static str, usize)> = pics
        .iter()
        .enumerate()
        .flat_map(|(i, (_, pic))| frames(pic).into_iter().map(move |(name, f)| (i, name, f)))
        .collect();
    let next = AtomicUsize::new(0);
    let done: Vec<Vec<(usize, [String; 2])>> = std::thread::scope(|s| {
        let workers: Vec<_> = (0..THREADS)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let j = next.fetch_add(1, Ordering::Relaxed);
                        let Some(&(i, _, f)) = jobs.get(j) else { break };
                        let (img, log) = pics[i].1.frame_logged(f);
                        let frame = hex(&Sha256::digest(&img.data));
                        let log = hex(&Sha256::digest(format!("{:?}", log.boxes).as_bytes()));
                        mine.push((j, [frame, log]));
                    }
                    mine
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().expect("a drawing thread"))
            .collect()
    });
    let mut pins = Pins::new();
    for (j, shas) in done.into_iter().flatten() {
        let (i, name, f) = jobs[j];
        pins.entry(pics[i].0.clone())
            .or_default()
            .insert(format!("{name} {f}"), shas);
    }
    pins
}

#[test]
fn boxings_frames_are_the_pinned_ones() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(PINS);
    let pics = pictures();
    // the bold pictures' duck and final-stretch frames are what they say (Task 3's crowd person is watched by them)
    for (name, pic) in &pics {
        let p = pic.ctx();
        if !p.arena_fx.on {
            continue;
        }
        let (t, deep) = deepest_duck(p);
        assert!(
            deep > 0.3,
            "{name}: the crowd ducks (the arena draws a duck past 0.3), deepest {deep} at {t}"
        );
        let fps = f64::from(p.show.grid.fps);
        let f = frames(pic)
            .iter()
            .find(|(n, _)| *n == "final stretch")
            .expect("the final-stretch frame")
            .1;
        let fin = p.arena_fx.fin(f as f64 / fps);
        assert!(fin == 1.0, "{name}: frame {f} is in the final stretch ({fin})");
        eprintln!(
            "{name}: duck {deep:.3} at frame {}, final stretch frame {f}",
            (t * fps) as usize
        );
    }
    let pins = draw_pins(&pics);
    assert_eq!(pins.len(), 10, "ten pictures");
    assert!(
        pins.values().all(|p| p.len() == FRAMES),
        "{FRAMES} frames each: {pins:?}"
    );
    if std::env::var_os("BOXING_PINS_WRITE").is_some() {
        std::fs::create_dir_all(path.parent().expect("a folder")).expect("the data folder");
        let text = serde_json::to_string_pretty(&pins).expect("the pins as JSON");
        std::fs::write(&path, text + "\n").expect("the pins are written");
        return;
    }
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let want: Pins = serde_json::from_str(&text).expect("the pins parse");
    let mut differ = Vec::new();
    for (pic, frames) in &want {
        for (frame, shas) in frames {
            match pins.get(pic).and_then(|p| p.get(frame)) {
                Some(got) if got == shas => {}
                Some(got) => {
                    let what = if got[0] != shas[0] { "pixels" } else { "draw log" };
                    differ.push(format!("  {pic}, {frame}: {what}"));
                }
                None => differ.push(format!("  {pic}, {frame}: not drawn")),
            }
        }
    }
    for (pic, frames) in &pins {
        for frame in frames.keys() {
            if want.get(pic).is_none_or(|w| !w.contains_key(frame)) {
                differ.push(format!("  {pic}, {frame}: not pinned"));
            }
        }
    }
    assert!(
        differ.is_empty(),
        "{} pinned frames differ:\n{}",
        differ.len(),
        differ.join("\n")
    );
}
