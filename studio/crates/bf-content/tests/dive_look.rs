//! Stage Dive's look: named moments of the four fights in `studio/fights/dive/`, found by rule from the recorded
//! match, for judging the picture by eye.
//!
//! `DIVE_LOOK_OUT=dir cargo test --release -p bf-content --test dive_look -- --ignored stills` writes them there,
//! 1080 x 1920 (`<fight>_<number>_<moment>.png`), with a contact sheet a fight at a third of the size
//! (`<fight>_sheet.png`). `DIVE_LOOK=name,name` keeps the fights and moments whose file names hold one of the names.
//! `DIVE_LOOK_FIGHTS=dir` looks at the fight files in another folder.
//! `DIVE_LOOK_AT=t,t` looks at those times (seconds; `ko+0.3`: after the K.O.) instead of the moments.
//! `DIVE_LOOK_POWERS=dir` writes every kit's own power there instead, and `DIVE_LOOK_SPECIALS=dir` every special, each
//! at four moments (0.1 s before it strikes, as it strikes, 0.12 s and 0.35 s after, by the picture's time), cropped
//! round the play from the finished frame at full scale: contact sheets of five rows, the name beside each.
//! `DIVE_LOOK_WIDE=1` shows the whole stage at a pixel a pixel instead, four rows to a sheet;
//! `DIVE_LOOK_AGES="-0.4,0,0.2,0.4"` four other moments; `DIVE_LOOK_POPS=1` a sticky's pop instead of its strike;
//! `DIVE_LOOK_KITS="FLUTE,HORN"` fights only these, more often, so all their specials fire
//! (`DIVE_LOOK_SEED=200`: others; `DIVE_LOOK_SEEDS=40`: that many fights a kit, 12 without), or with `DIVE_LOOK_FIGHTS`
//! only those files' fights; `DIVE_LOOK_FORM=Wave` keeps the specials of one form; and `DIVE_LOOK_EACH_WAY=1` shows a
//! special once for each way it goes; `DIVE_LOOK_FOE=UKULELE` fights those instead of TUBAs (whose special an IDENTITY
//! CRISIS copies). `DIVE_LOOK_WAYS=dir` writes every kit's own power going each of the eight ways, to
//! see what covers whom. `DIVE_LOOK` keeps the rows whose names hold one of its words.
//! `timings` prints how long a frame takes on one thread beside Boxing's.
//! `costs` prints what each special's frames cost beside a quiet one's.
//! `strip` writes the camera's way through three turns or the end in small stills (`DIVE_LOOK_STRIP`).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use bf_core::fightfile::FightFile;
use bf_picture::dive::DivePicture;
use bf_picture::dive::geo::Geo;
use bf_picture::dive::powers::{Play, Powers, Strike};
use bf_picture::dive::{cam_at, cam_plan, picture_time};
use bf_picture::img::{Img, Rgb8};
use bf_stagedive::kit::KITS;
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
    let fell = m.turns.iter().find_map(|t| t.falls.first());
    add("breaking", fell.map(|f| f.0 - 0.3));
    add("broken", fell.map(|f| f.0 + 0.15));
    let powers = Powers::new(m, &Geo::new(m.stage));
    let mut hits = (powers.plays().iter().flat_map(|p| &p.strikes)).flat_map(|s| s.hits.iter().map(move |h| (s.t, h)));
    add("ledwall", hits.find(|(_, h)| h.wall).map(|(t, h)| t + h.slide + 0.06));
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

/// A strike to look at: its name, its fight's number, when it strikes and where it plays (floor points).
struct Row {
    name: String,
    fight: usize,
    t: f64,
    around: Vec<(f64, f64)>,
}

/// How little a play shows of its power: 0 when it pushes someone over boards, 1 when it does anything at all, else 2.
fn shows_little(p: &Play) -> u8 {
    if p.strikes.iter().any(|s| s.hits.iter().any(|h| h.len > 0)) {
        0
    } else if p.strikes.iter().any(|s| !s.nobody) {
        1
    } else {
        2
    }
}

/// Two squads play a match from `seed`, and the fight file it comes from.
fn squads(names: &[Vec<String>; 2], seed: u64) -> (FightFile, Match) {
    let base = include_str!("../../../fights/dive/pairs.toml");
    let mut ff = FightFile::parse(base).expect("a fight file");
    ff.fighters = names.iter().map(|s| s[0].clone()).collect();
    ff.dive.kind = "squads".to_string();
    ff.dive.sides = names.to_vec();
    ff.tempo_bpm = 30.0 * 240.0 / VIDEO;
    ff.music.roles = Default::default();
    let m = run(&Setup::from_fight_file(&ff, seed).expect("the set-up"), true);
    (ff, m)
}

/// Two of the kit `name` against two TUBAs (a fight file's two fighters differ), or two of `DIVE_LOOK_FOE`.
fn against_tubas(name: &str) -> [Vec<String>; 2] {
    let foe = std::env::var("DIVE_LOOK_FOE").unwrap_or("TUBA".to_string());
    let foe = if name == foe { "TROMBONE" } else { &foe };
    [name, foe].map(|n| vec![n.to_string(); 2])
}

/// Whether `only` keeps `name`: it names nothing, or a part of it.
fn kept(name: &str, only: &[&str]) -> bool {
    only.is_empty() || only.iter().any(|o| name.contains(o))
}

/// The fights the strikes are taken from: each kit's squad of two against two TUBAs, from the first seed where it plays
/// its own power best ([`shows_little`]; of the kits `only` names, all if it names none), then fights for the specials
/// those lack.
fn kit_fights(only: &[&str]) -> Vec<Fight> {
    let little = |m: &Match| {
        let powers = Powers::new(m, &Geo::new(m.stage));
        let own = |p: &&Play| p.special.is_none() && m.fighters[p.who].side == 0;
        powers.plays().iter().filter(own).map(shows_little).min().unwrap_or(2)
    };
    let mut jobs: Vec<(String, [Vec<String>; 2], Option<u64>)> = Vec::new();
    for k in KITS {
        jobs.push((k.fighter.to_string(), against_tubas(k.fighter), None));
    }
    for (a, b, n, seed) in [("EUPHONIUM", "TURNTABLES", 2, 29), ("TENOR SAX", "TUBA", 3, 2)] {
        jobs.push((
            a.to_string(),
            [vec![a.to_string(); n], vec![b.to_string(); n]],
            Some(seed),
        ));
    }
    jobs.retain(|j| kept(&j.0, only));
    // the kits asked for by name, in more fights, so that all their specials fire
    let kits = std::env::var("DIVE_LOOK_KITS").unwrap_or_default().to_uppercase();
    let kits: Vec<&str> = kits.split(',').filter(|s| !s.is_empty()).collect();
    if !kits.is_empty() {
        jobs.clear();
        for k in KITS.iter().filter(|k| kits.contains(&k.fighter)) {
            let number = |name| std::env::var(name).ok().and_then(|n| n.parse::<u64>().ok());
            let first = number("DIVE_LOOK_SEED").unwrap_or(100);
            for seed in first..first + number("DIVE_LOOK_SEEDS").unwrap_or(12) {
                jobs.push((k.fighter.to_string(), against_tubas(k.fighter), Some(seed)));
            }
        }
    }
    // (of those only the ones where the form asked for fires: a fight's picture takes far longer than the fight)
    let form = std::env::var("DIVE_LOOK_FORM").unwrap_or_default();
    if !kits.is_empty() && !form.is_empty() {
        jobs.retain(|(name, names, seed)| {
            let (_, m) = squads(names, seed.unwrap_or(0));
            // (an IDENTITY CRISIS has the form of what it copies)
            (Powers::new(&m, &Geo::new(m.stage)).plays().iter()).any(|p| {
                m.fighters[p.who].name == *name && p.special.is_some_and(|sp| form == format!("{:?}", sp.form))
            })
        });
    }
    let made: Vec<std::sync::OnceLock<Fight>> = jobs.iter().map(|_| Default::default()).collect();
    on_all_cores(jobs.len(), |i| {
        let (name, names, seed) = &jobs[i];
        let (ff, m) = match seed {
            Some(seed) => squads(names, *seed),
            None => {
                let mut best = (3, squads(names, 0));
                for seed in 0..80 {
                    let fight = squads(names, seed);
                    let k = little(&fight.1);
                    if k < best.0 {
                        best = (k, fight);
                    }
                    if k == 0 {
                        break;
                    }
                }
                best.1
            }
        };
        let m = Arc::new(m);
        let fight = Fight {
            name: name.clone(),
            pic: bf_content::build_dive_picture(m.clone(), &ff, 30).expect("the picture"),
            m,
        };
        assert!(made[i].set(fight).is_ok(), "made once");
    });
    made.into_iter().filter_map(|m| m.into_inner()).collect()
}

/// The frame of the video of `m` whose picture time comes nearest to `want`.
fn frame_near(m: &Match, want: f64) -> usize {
    let off = |f: usize| (picture_time(m, f as f64 / 30.0) - want).abs();
    ((want * 30.0) as usize..)
        .take(20)
        .min_by(|&a, &b| off(a).total_cmp(&off(b)))
        .expect("a frame")
}

/// Every kit's own power (or, `specials`, every special once) in `fights`, in their order.
fn strikes(fights: &[Fight], specials: bool) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for (i, fight) in fights.iter().enumerate() {
        let geo = Geo::new(fight.m.stage);
        let powers = Powers::new(&fight.m, &geo);
        let side = |p: &Play| fight.m.fighters[p.who].side;
        let mut plays: Vec<&Play> = powers
            .plays()
            .iter()
            .filter(|p| p.special.is_some() == specials)
            .collect();
        if !specials {
            plays.retain(|p| side(p) == 0);
            // the first that pushes someone over boards, else that does anything
            plays.sort_by_key(|p| shows_little(p));
            plays.truncate(1);
        }
        for p in plays {
            let name = if specials {
                let turn = fight.m.turns.iter().find(|t| t.t_one == p.t_one);
                match turn.map(|t| &t.play) {
                    Some(TurnPlay::Special { name, .. }) => name.clone(),
                    _ => continue,
                }
            } else {
                fight.name.clone()
            };
            let form = std::env::var("DIVE_LOOK_FORM").unwrap_or_default();
            let other = |sp: bf_picture::dive::powers::Fired| form != format!("{:?}", sp.form);
            if rows.iter().any(|r| r.name == name) || (!form.is_empty() && p.special.is_none_or(other)) {
                continue;
            }
            let Some(s) = p.strikes.iter().find(|s| !s.hits.is_empty()).or(p.strikes.first()) else {
                continue;
            };
            let way = s.hits.first().and_then(|h| h.dir);
            let name = match way.filter(|_| std::env::var_os("DIVE_LOOK_EACH_WAY").is_some()) {
                Some(d) if d.dr > 0 => format!("{name}, NEAR"),
                Some(d) if d.dr < 0 => format!("{name}, FAR"),
                Some(d) if d.dc < 0 => format!("{name}, LEFT"),
                Some(_) => format!("{name}, RIGHT"),
                None => name,
            };
            if rows.iter().any(|r| r.name == name) {
                continue;
            }
            let pop = fight.m.turns.iter().flat_map(|t| &t.pops).next().map(|e| e.t_strike);
            let pop = std::env::var_os("DIVE_LOOK_POPS").and(pop);
            rows.push(Row {
                name,
                fight: i,
                t: pop.unwrap_or(s.t),
                around: around(s, &geo),
            });
        }
    }
    rows
}

/// Where the strike `s` plays, floor points.
fn around(s: &Strike, geo: &Geo) -> Vec<(f64, f64)> {
    let ends = s.hits.iter().flat_map(|h| h.path.iter().chain([&h.at]));
    let marks = s.cracked.iter().chain(&s.wet).chain(&s.walls).chain(&s.leapt);
    ends.chain(marks)
        .chain([&s.from])
        .map(|q| geo.tc(f64::from(q.c), f64::from(q.r)))
        .collect()
}

/// The own powers of the kits `only` names pushing someone in each of the eight ways (those they never do in 300 matches
/// left out), a fight each.
fn ways(only: &[&str]) -> (Vec<Fight>, Vec<Row>) {
    const WAYS: [((i8, i8), &str); 8] = [
        ((1, 0), "RIGHT"),
        ((1, 1), "RIGHT, NEAR"),
        ((0, 1), "NEAR"),
        ((-1, 1), "LEFT, NEAR"),
        ((-1, 0), "LEFT"),
        ((-1, -1), "LEFT, FAR"),
        ((0, -1), "FAR"),
        ((1, -1), "RIGHT, FAR"),
    ];
    let kits: Vec<&str> = KITS.iter().map(|k| k.fighter).filter(|k| kept(k, only)).collect();
    let made: Vec<std::sync::OnceLock<(Fight, Row)>> = (0..kits.len() * 8).map(|_| Default::default()).collect();
    on_all_cores(made.len(), |i| {
        let (kit, (way, word)) = (kits[i / 8], WAYS[i % 8]);
        let name = format!("{kit} {word}");
        for seed in 0..300 {
            let (ff, m) = squads(&against_tubas(kit), seed);
            let geo = Geo::new(m.stage);
            let powers = Powers::new(&m, &geo);
            let own = |p: &&Play| p.special.is_none() && m.fighters[p.who].side == 0;
            let goes = |s: &&Strike| {
                let to = |a: i8, b: i8| (b - a).signum();
                let sent = s.hits.first().filter(|h| h.len > 0);
                // (one it trades places with stands on its square by then; a crack or a wall pushes no one at first)
                let toward = if s.swap.is_some() {
                    sent.and_then(|h| h.dir).map(|d| (d.dc, d.dr))
                } else if let Some((_, d)) = s.stuck {
                    Some((d.dc, d.dr))
                } else {
                    (s.cracked.first().or(s.walls.first()).copied())
                        .or(sent.map(|h| h.at))
                        .map(|q| (to(s.from.c, q.c), to(s.from.r, q.r)))
                };
                toward == Some(way)
            };
            let Some(s) = powers.plays().iter().filter(own).flat_map(|p| &p.strikes).find(goes) else {
                continue;
            };
            let row = Row {
                name: name.clone(),
                fight: i,
                t: s.t,
                around: around(s, &geo),
            };
            let m = Arc::new(m);
            let pic = bf_content::build_dive_picture(m.clone(), &ff, 30).expect("the picture");
            assert!(made[i].set((Fight { name, m, pic }, row)).is_ok(), "made once");
            return;
        }
    });
    let (fights, mut rows): (Vec<Fight>, Vec<Row>) = made.into_iter().filter_map(|m| m.into_inner()).unzip();
    for (i, row) in rows.iter_mut().enumerate() {
        row.fight = i;
    }
    (fights, rows)
}

/// The contact sheets `<name>_<number>.png` of the rows, five to a sheet, four moments each.
fn contact_sheets(dir: &Path, name: &str, fights: &[Fight], rows: &[Row]) {
    /// A crop, picture pixels.
    const CLOSE: (usize, usize) = (270, 210);
    let wide = std::env::var_os("DIVE_LOOK_WIDE").is_some();
    let crop = if wide { (360, 430) } else { CLOSE };
    let rows_a_page = if wide { 4 } else { 5 };
    let ages: Vec<f64> = std::env::var("DIVE_LOOK_AGES")
        .map(|s| s.split(',').filter_map(|v| v.parse().ok()).collect())
        .unwrap_or_default();
    let ages = <[f64; 4]>::try_from(ages).unwrap_or([-0.1, 0.0, 0.12, 0.35]);
    std::fs::create_dir_all(dir).expect("the folder");
    let shots: Vec<std::sync::OnceLock<Rgb8>> = (0..rows.len() * 4).map(|_| Default::default()).collect();
    on_all_cores(shots.len(), |i| {
        let row = &rows[i / 4];
        let fight = &fights[row.fight];
        let want = row.t + ages[i % 4];
        let f = frame_near(&fight.m, want);
        let img = fight.pic.frame(f);
        let geo = Geo::new(fight.m.stage);
        let view = geo.view(cam_at(&cam_plan(&fight.m, &geo), f as f64 / 30.0), (0.0, 0.0));
        let at: Vec<(f64, f64)> = row.around.iter().map(|p| view.to_screen(p.0, p.1, 30.0)).collect();
        let mid = |k: fn(&(f64, f64)) -> f64, size: usize, crop: usize| {
            let (lo, hi) = at
                .iter()
                .map(k)
                .fold((f64::MAX, f64::MIN), |(l, h), v| (l.min(v), h.max(v)));
            ((lo + hi) / 2.0 - crop as f64 / 2.0).clamp(0.0, (size - crop) as f64) as usize
        };
        let (x0, y0) = (mid(|p| p.0, img.w, crop.0), mid(|p| p.1, img.h, crop.1));
        let mut out: Rgb8 = Img::new(crop.0, crop.1, 3);
        for y in 0..crop.1 {
            for x in 0..crop.0 {
                out.px_mut(x, y).copy_from_slice(img.px(x0 + x, y0 + y));
            }
        }
        if i % 4 == 0 {
            let words = bf_picture::font::text_mask(&row.name, 1);
            for y in 0..words.h + 4 {
                for x in 0..(words.w + 4).min(crop.0) {
                    let on =
                        (2..words.h + 2).contains(&y) && (2..words.w + 2).contains(&x) && words.px(x - 2, y - 2)[0] > 0;
                    out.px_mut(x, y).copy_from_slice(&[if on { 255 } else { 0 }; 3]);
                }
            }
        }
        shots[i]
            .set(if wide { out } else { bf_picture::upscale3(&out) })
            .expect("drawn once");
    });
    let shots: Vec<Rgb8> = shots.into_iter().filter_map(|s| s.into_inner()).collect();
    for (n, page) in shots.chunks(4 * rows_a_page).enumerate() {
        let (w, h) = (page[0].w + 6, page[0].h + 6);
        let mut out: Rgb8 = Img::new(4 * w, page.len().div_ceil(4) * h, 3);
        for (i, shot) in page.iter().enumerate() {
            for y in 0..shot.h {
                for x in 0..shot.w {
                    out.px_mut(i % 4 * w + x, i / 4 * h + y).copy_from_slice(shot.px(x, y));
                }
            }
        }
        write(&dir.join(format!("{name}_{n}.png")), &out);
    }
}

#[test]
#[ignore = "writes stills to look at: DIVE_LOOK_OUT=dir"]
fn stills() {
    let mut sheets = false;
    for (switch, what) in [
        ("DIVE_LOOK_POWERS", "powers"),
        ("DIVE_LOOK_SPECIALS", "specials"),
        ("DIVE_LOOK_WAYS", "ways"),
    ] {
        let Some(dir) = std::env::var_os(switch) else { continue };
        let only = std::env::var("DIVE_LOOK").unwrap_or_default().to_uppercase();
        let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
        let (fights, rows) = if what == "ways" {
            ways(&only)
        } else {
            let specials = what == "specials";
            let fights = if std::env::var_os("DIVE_LOOK_FIGHTS").is_some() {
                self::fights()
            } else {
                kit_fights(if specials { &[] } else { &only[..] })
            };
            let mut rows = strikes(&fights, specials);
            rows.retain(|r| kept(&r.name, &only));
            (fights, rows)
        };
        contact_sheets(Path::new(&dir), what, &fights, &rows);
        sheets = true;
    }
    if sheets && std::env::var_os("DIVE_LOOK_OUT").is_none() {
        return;
    }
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
/// bar, ten a row (`<fight>_end.png`). `DIVE_LOOK_STRIP=12.5:0.1:20` writes twenty stills from 12.5 s on, 0.1 s apart (`ko+1:0.1:20`:
/// from 1 s after the K.O.; `<fight>_strip.png`).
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
        let own: Vec<&str> = what.split(':').collect();
        let own = <[&str; 3]>::try_from(own).ok();
        let times: Vec<f64> = if let Some([from, step, n]) = own {
            let from = match from.strip_prefix("ko") {
                Some(after) => m.t_ko.expect("a K.O.") + after.parse().unwrap_or(0.0),
                None => from.parse().expect("a time"),
            };
            let step: f64 = step.parse().expect("a step");
            let all = (0..n.parse::<u32>().expect("how many")).map(|i| from + step * f64::from(i));
            all.filter(|t| (0.0..VIDEO).contains(t)).collect()
        } else if what == "end" {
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
    let every: usize = every.unwrap_or(61);
    let only = std::env::var("DIVE_LOOK").unwrap_or_default();
    let mut fights = fights();
    fights.retain(|f| only.is_empty() || only.split(',').any(|o| f.name.contains(o)));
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
        let worst: Vec<String> = ms
            .iter()
            .take(5)
            .map(|(took, f)| format!("{:.2} at {f}", took / one))
            .collect();
        println!(
            "{}: {all:.1} ms, {:.2} of Boxing's; the slowest {} ({pixels:016x})",
            fight.name,
            all / one,
            worst.join(", ")
        );
        // a calm stretch and the winners' shot as the video draws them, frame after frame, nothing kept from before
        let calm = fight.m.turns.get(1).map(|t| t.t_end - 0.5 * fight.m.clock.bar);
        for (what, from) in [("calm", calm), ("the winners", fight.m.t_ko.map(|k| k + 3.0))] {
            let Some(from) = from else { continue };
            let t0 = cpu_ms();
            for k in 0..45 {
                fight.pic.frame((from * 30.0) as usize + k);
            }
            println!("  {what}: {:.2} of Boxing's", (cpu_ms() - t0) / 45.0 / one);
        }
    }
}

/// What each special costs (`DIVE_LOOK` keeps those whose names hold one of its words; `DIVE_LOOK_KITS`, `_FORM`, `_SEED`
/// and `_SEEDS` as for the stills): the processor time of a frame 0.1 s before its strike, at it, 0.12 s and 0.3 s after
/// it, over that of the quiet frames of its fight, each the best of five. The number at a line's end stands for the frames'
/// pixels, as in [`timings`].
#[test]
#[ignore = "timings: -- --ignored --nocapture costs"]
fn costs() {
    let only = std::env::var("DIVE_LOOK").unwrap_or_default().to_uppercase();
    let only: Vec<&str> = only.split(',').filter(|s| !s.is_empty()).collect();
    let fights = kit_fights(&[]);
    let mut rows = strikes(&fights, true);
    rows.retain(|r| kept(&r.name, &only));
    let best = |pic: &DivePicture, f: usize| {
        let once = |_| {
            let t0 = cpu_ms();
            let img = pic.frame(f);
            (cpu_ms() - t0, img)
        };
        (0..5).map(once).min_by(|a, b| a.0.total_cmp(&b.0)).expect("five")
    };
    let mut lines: Vec<(f64, String)> = Vec::new();
    for r in &rows {
        let fight = &fights[r.fight];
        // (a moment before the first turns' ends nothing goes on)
        let quiet: Vec<f64> = (fight.m.turns.iter().filter(|t| t.outs.is_empty() && t.falls.is_empty()))
            .take(5)
            .map(|t| best(&fight.pic, frame_near(&fight.m, t.t_end - 0.1)).0)
            .collect();
        let quiet = quiet.iter().sum::<f64>() / quiet.len().max(1) as f64;
        let mut pixels = 0xcbf2_9ce4_8422_2325u64;
        let took = [-0.1, 0.0, 0.12, 0.3].map(|age| {
            let (ms, img) = best(&fight.pic, frame_near(&fight.m, r.t + age));
            for &v in &img.data {
                pixels = (pixels ^ u64::from(v)).wrapping_mul(0x0100_0000_01b3);
            }
            ms / quiet
        });
        let k = took.map(|k| format!("{k:.2}")).join(" ");
        lines.push((
            took.iter().copied().fold(0.0, f64::max),
            format!("{:<24} {k}  of {quiet:.1} ms ({pixels:016x})", r.name),
        ));
    }
    lines.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (_, line) in lines {
        println!("{line}");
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
