//! The balance and pace tuner (plan Task 10, ruling 27).
//!
//! `cargo run --release -p bf-stagedive --example tune -- [--bars 30] [--seeds 20] [--rounds 6] [--samples 600]
//! [--write] [--report-only] [--only-bars N] [--caution X] [--warm-up N]`
//!
//! Plays every ordered pair of the 49 as a one on one and as squads of 3 (Line, Auto stage, seeds from `1 << 40`) and
//! prints, per fighter, its win share in each (over the matches with a K.O.), its share of matches with no K.O. and
//! with a K.O. far too early, and its own fit share (target 2); then the K.O. turn histograms. With `--write` it
//! repeats for up to `--rounds` rounds, moving one step (see `step`) each fighter whose win share (the two kinds
//! averaged) is under 0.42 or over 0.58, or whose own fit share is under 2.5 percent (up when its matches stall, down
//! when its K.O.s come far too early), never back to numbers it already played that were out on the other side (it
//! keeps the nearer of the two instead), and writes `data/tuning.json` (sorted keys, only what differs from the Powers
//! table). Then it reports, at 24, 30, 36 and 44 bars (or `--only-bars`), for one on one, squads of 2, 3 and 4, mixed
//! pairs (same-family partners) and Free For Alls of 4 and 6 with fighters drawn from all 49 (`--samples` matches
//! each): the share of matches whose K.O. lands in the window and the share that fits (target 1, at least 1 percent
//! since ruling 28: the window, FT3, FT5 and LC4 as Task 12 defines them, written again here). `--caution` and
//! `--warm-up` play every match with that set-up constant in place of the engine's own, to measure them. Every core is
//! used.
//!
//! Without `--write` it measures the numbers in `data/tuning.json` as they are, which is how the hand steps after
//! the last tuner run were checked (`docs/studio/stage-dive/tuning-report.md` lists them).

use bf_core::rng::Generator;
use bf_stagedive::kit::{KITS, Kit, LINE, Shape, set_tuning};
use bf_stagedive::lineup::{Formation, Kind};
use bf_stagedive::play::{Setup, run};
use bf_stagedive::record::{Match, TurnPlay};
use bf_stagedive::time::{Clock, KO_WINDOW};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A fighter's tunable numbers.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct Numbers {
    sends: u8,
    reach: u8,
    taps: u8,
}

/// The options from the command line.
struct Options {
    bars: u32,
    seeds: u64,
    rounds: usize,
    samples: u64,
    write: bool,
    report_only: bool,
    only_bars: Option<u32>,
    over: Over,
}

/// Set-up constants the command line sets in place of the engine's own (to measure them).
#[derive(Clone, Copy, Debug, Default)]
struct Over {
    caution: Option<f64>,
    warm_up: Option<u16>,
}

fn options() -> Options {
    let mut o = Options {
        bars: 30,
        seeds: 20,
        rounds: 6,
        samples: 600,
        write: false,
        report_only: false,
        only_bars: None,
        over: Over::default(),
    };
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let value = || args.get(i + 1).cloned().unwrap_or_default();
        match args[i].as_str() {
            "--bars" => o.bars = value().parse().expect("--bars N"),
            "--seeds" => o.seeds = value().parse().expect("--seeds N"),
            "--rounds" => o.rounds = value().parse().expect("--rounds N"),
            "--samples" => o.samples = value().parse().expect("--samples N"),
            "--caution" => o.over.caution = Some(value().parse().expect("--caution X")),
            "--warm-up" => o.over.warm_up = Some(value().parse().expect("--warm-up N")),
            "--only-bars" => o.only_bars = Some(value().parse().expect("--only-bars N")),
            "--write" => {
                o.write = true;
                i += 1;
                continue;
            }
            "--report-only" => {
                o.report_only = true;
                i += 1;
                continue;
            }
            other => panic!("unknown option {other}"),
        }
        i += 2;
    }
    o
}

/// The clock of a video with `bars` bars.
fn clock(bars: u32) -> Clock {
    let c = Clock::of_tempo(f64::from(bars) * 240.0 / 61.0);
    assert_eq!(c.bars, bars);
    c
}

fn tuning_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/tuning.json")
}

/// Every fighter's numbers: the table's, with the tuning file's on top.
fn read_numbers() -> Vec<Numbers> {
    let text = std::fs::read_to_string(tuning_path()).expect("data/tuning.json");
    let file: BTreeMap<String, BTreeMap<String, u8>> = serde_json::from_str(&text).expect("tuning.json reads");
    KITS.iter()
        .map(|k| {
            let t = file.get(k.fighter);
            let get = |key: &str, d: u8| t.and_then(|t| t.get(key)).copied().unwrap_or(d);
            Numbers {
                sends: get("sends", k.power.sends),
                reach: get("reach", k.power.reach),
                taps: get("taps", k.power.taps),
            }
        })
        .collect()
}

/// Writes the numbers that differ from the table, sorted by roster key.
fn write_numbers(numbers: &[Numbers]) {
    let mut file: BTreeMap<&str, BTreeMap<&str, u8>> = BTreeMap::new();
    for (k, n) in KITS.iter().zip(numbers) {
        let mut entry = BTreeMap::new();
        if n.sends != k.power.sends {
            entry.insert("sends", n.sends);
        }
        if n.reach != k.power.reach {
            entry.insert("reach", n.reach);
        }
        if n.taps != k.power.taps {
            entry.insert("taps", n.taps);
        }
        if !entry.is_empty() {
            file.insert(k.fighter, entry);
        }
    }
    let text = serde_json::to_string_pretty(&file).expect("tuning writes") + "\n";
    std::fs::write(tuning_path(), text).expect("write data/tuning.json");
}

/// Kits of our own with these numbers (the process's tuning is empty, so they fight as given).
fn roster(numbers: &[Numbers]) -> Vec<&'static Kit> {
    KITS.iter()
        .zip(numbers)
        .map(|(k, n)| {
            let mut kit = *k;
            kit.power.sends = n.sends;
            kit.power.reach = n.reach;
            kit.power.taps = n.taps;
            &*Box::leak(Box::new(kit))
        })
        .collect()
}

/// A set-up from roster indices, side by side, with the default stage and formation.
fn setup(kind: Kind, sides: &[Vec<usize>], kits: &[&'static Kit], bars: u32, seed: u64, over: Over) -> Setup {
    let names: Vec<Vec<String>> = sides
        .iter()
        .map(|s| s.iter().map(|&i| KITS[i].fighter.to_string()).collect())
        .collect();
    let mut s = Setup::new(kind, &names, None, None, Formation::Line, clock(bars), seed).expect("a fair set-up");
    s.sides = sides
        .iter()
        .map(|side| side.iter().map(|&i| kits[i]).collect())
        .collect();
    if let Some(c) = over.caution {
        s.caution = c;
    }
    if let Some(w) = over.warm_up {
        s.warm_up = w;
    }
    s
}

/// The four checks of Stage Dive's beat sheet (design 8.4, as Task 12 defines them).
#[derive(Clone, Copy, Debug, Default)]
struct Checks {
    window: bool,
    ft3: bool,
    ft5: bool,
    lc4: bool,
}

impl Checks {
    fn fit(self) -> bool {
        self.window && self.ft3 && self.ft5 && self.lc4
    }
}

fn checks(m: &Match) -> Checks {
    let window = m.t_ko.is_some_and(|t| (KO_WINDOW.0..=KO_WINDOW.1).contains(&t));
    let duel = m.kind == Kind::Duel;
    let ffa = m.kind == Kind::FreeForAll;
    // FT3: every fighter was the mover at least once before it went out (a one on one: over the match).
    let ft3 = (0..m.fighters.len()).all(|f| {
        let moved = m.turns.iter().position(|t| t.mover == Some(f));
        let out = m.turns.iter().position(|t| t.outs.iter().any(|o| o.who == f));
        match (moved, out) {
            (None, _) => false,
            (Some(_), _) if duel => true,
            (Some(mv), Some(o)) => mv <= o,
            (Some(_), None) => true,
        }
    });
    // FT5: each side fired LV2 and LV3; a Free For All each level by anyone.
    let sides = if ffa { 1 } else { 2 };
    let mut fired = vec![[false; 2]; sides];
    for t in &m.turns {
        if let TurnPlay::Special { level, .. } = &t.play {
            let s = if ffa { 0 } else { t.side as usize };
            match level {
                bf_stagedive::kit::Level::Lv2 => fired[s][0] = true,
                bf_stagedive::kit::Level::Lv3 => fired[s][1] = true,
                bf_stagedive::kit::Level::Low => {}
            }
        }
    }
    let ft5 = fired.iter().all(|f| f[0] && f[1]);
    // LC4: two sides but a one on one: a lead change, or the winners end with one left, or keep everyone.
    let lc4 = if duel || ffa {
        true
    } else {
        let start: Vec<i32> = (0..2u8)
            .map(|s| m.fighters.iter().filter(|f| f.side == s).count() as i32)
            .collect();
        let mut count = start.clone();
        // the side with more on the stage leads from the start (uneven sides after Balance's extra fighter)
        let mut leader: Option<u8> = match start[0].cmp(&start[1]) {
            std::cmp::Ordering::Greater => Some(0),
            std::cmp::Ordering::Less => Some(1),
            std::cmp::Ordering::Equal => None,
        };
        let mut changes = 0;
        for t in &m.turns {
            let mut outs: Vec<_> = t.outs.iter().collect();
            outs.sort_by(|a, b| a.t.total_cmp(&b.t));
            for o in outs {
                count[m.fighters[o.who].side as usize] -= 1;
                let new = match count[0].cmp(&count[1]) {
                    std::cmp::Ordering::Greater => Some(0),
                    std::cmp::Ordering::Less => Some(1),
                    std::cmp::Ordering::Equal => leader,
                };
                if leader.is_some() && new != leader {
                    changes += 1;
                }
                leader = new;
            }
            count = t.on_stage.iter().map(|&c| i32::from(c)).collect();
        }
        match (m.winner, m.turns.last()) {
            (Some(w), Some(last)) => {
                let left = i32::from(last.on_stage[w as usize]);
                changes > 0 || left == 1 || left == start[w as usize]
            }
            _ => false,
        }
    };
    Checks { window, ft3, ft5, lc4 }
}

/// One match's result, as the tuner counts it.
#[derive(Clone, Copy, Debug)]
struct Outcome {
    winner: Option<u8>,
    ko_turn: Option<u32>,
    checks: Checks,
    turns: u32,
}

fn outcome(m: &Match) -> Outcome {
    Outcome {
        winner: m.winner,
        ko_turn: m.ko_turn,
        checks: checks(m),
        turns: m.turns.len() as u32,
    }
}

/// Runs `jobs` on every core, results in job order.
fn par_map<J: Sync, R: Send>(jobs: &[J], f: impl Fn(&J) -> R + Sync) -> Vec<R> {
    let workers = std::thread::available_parallelism().map_or(4, |n| n.get());
    let next = AtomicUsize::new(0);
    let mut parts: Vec<Vec<(usize, R)>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                scope.spawn(|| {
                    let mut out = Vec::new();
                    loop {
                        let i = next.fetch_add(1, Ordering::Relaxed);
                        if i >= jobs.len() {
                            break out;
                        }
                        out.push((i, f(&jobs[i])));
                    }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().expect("a worker")).collect()
    });
    let mut all: Vec<(usize, R)> = parts.drain(..).flatten().collect();
    all.sort_by_key(|x| x.0);
    all.into_iter().map(|x| x.1).collect()
}

/// Per fighter, per kind (0 one on one, 1 squads of 3): matches, K.O.s, wins, fits, K.O.s far too early.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    games: u32,
    kos: u32,
    wins: u32,
    fits: u32,
    early: u32,
}

/// The every-pair test at `bars`: per fighter and kind, and the K.O. turn histograms by kind.
struct Pairs {
    tally: Vec<[Tally; 2]>,
    hist: [BTreeMap<u32, u32>; 2],
    turns: [u64; 2],
}

const BALANCE_KINDS: [Kind; 2] = [Kind::Duel, Kind::Squads];

fn every_pair(numbers: &[Numbers], bars: u32, seeds: u64, over: Over) -> Pairs {
    let kits = roster(numbers);
    let n = KITS.len();
    let mut jobs = Vec::new();
    for a in 0..n {
        for b in (0..n).filter(|&b| b != a) {
            for k in 0..2 {
                jobs.push((a, b, k));
            }
        }
    }
    let window = clock(bars).ko_turns()[0];
    let results = par_map(&jobs, |&(a, b, k)| {
        (0..seeds)
            .map(|i| {
                let sides = if k == 0 {
                    vec![vec![a], vec![b]]
                } else {
                    vec![vec![a; 3], vec![b; 3]]
                };
                let s = setup(BALANCE_KINDS[k], &sides, &kits, bars, (1 << 40) + i, over);
                outcome(&run(&s, false))
            })
            .collect::<Vec<_>>()
    });
    let mut p = Pairs {
        tally: vec![[Tally::default(); 2]; n],
        hist: [BTreeMap::new(), BTreeMap::new()],
        turns: [0; 2],
    };
    for (&(a, b, k), outs) in jobs.iter().zip(&results) {
        for o in outs {
            *p.hist[k].entry(o.ko_turn.unwrap_or(0)).or_default() += 1;
            p.turns[k] += u64::from(o.turns);
            for (side, f) in [(0u8, a), (1, b)] {
                let t = &mut p.tally[f][k];
                t.games += 1;
                if o.ko_turn.is_some() {
                    t.kos += 1;
                }
                if o.winner == Some(side) {
                    t.wins += 1;
                }
                if o.checks.fit() {
                    t.fits += 1;
                }
                if o.ko_turn.is_some_and(|ko| ko + 4 < window) {
                    t.early += 1;
                }
            }
        }
    }
    p
}

fn share(x: u32, of: u32) -> f64 {
    if of == 0 { 0.0 } else { f64::from(x) / f64::from(of) }
}

/// A fighter's win share: its two kinds averaged, each over the matches with a K.O.
fn win_share(t: &[Tally; 2]) -> f64 {
    (share(t[0].wins, t[0].kos) + share(t[1].wins, t[1].kos)) / 2.0
}

fn stall_share(t: &[Tally; 2]) -> f64 {
    share(t[0].games - t[0].kos + t[1].games - t[1].kos, t[0].games + t[1].games)
}

fn early_share(t: &[Tally; 2]) -> f64 {
    share(t[0].early + t[1].early, t[0].games + t[1].games)
}

fn fit_share(t: &[Tally; 2]) -> f64 {
    share(t[0].fits + t[1].fits, t[0].games + t[1].games)
}

/// One step stronger (`up`) or weaker for a fighter. A move for win share goes by reach first, when the table's
/// reach is a number from 2 to 5 (it moves from 1 to 6); a move for pace (stalls, K.O.s far too early) by sends
/// first, from 1 to 3; each falls back on the other. A power that sends nothing (Crack) moves by reach only; a Spin
/// uses none of the numbers (its shove is 1, ruling 31) and never moves. Taps, and a reach of the whole line, are
/// left to a hand step. `None`: no step left.
fn step(k: &Kit, n: Numbers, up: bool, pace: bool) -> Option<Numbers> {
    let base = k.power.reach;
    let by_reach = |n: Numbers| {
        let r = if up { n.reach + 1 } else { n.reach - 1 };
        ((2..=5).contains(&base) && (1..=6).contains(&r)).then_some(Numbers { reach: r, ..n })
    };
    let by_sends = |n: Numbers| {
        let s = if up { n.sends + 1 } else { n.sends.wrapping_sub(1) };
        (n.sends > 0 && (1..=3).contains(&s)).then_some(Numbers { sends: s, ..n })
    };
    match k.power.shape {
        Shape::Spin => None,
        Shape::Crack => by_reach(n),
        _ if pace => by_sends(n).or_else(|| by_reach(n)),
        _ => by_reach(n).or_else(|| by_sends(n)),
    }
}

fn print_pairs(p: &Pairs, numbers: &[Numbers], bars: u32) {
    println!("fighter                    sends reach taps | duel  squad  avg  | no KO  early | fit");
    for (i, k) in KITS.iter().enumerate() {
        let t = &p.tally[i];
        let n = numbers[i];
        let ws = win_share(t);
        let flag = if !(0.40..=0.60).contains(&ws) || fit_share(t) < 0.01 {
            " <"
        } else {
            ""
        };
        println!(
            "{:<26} {:>5} {:>5} {:>4} | {:.2}  {:.2}  {:.2}  | {:>4.0}%  {:>4.0}% | {:.1}%{flag}",
            k.fighter,
            n.sends,
            if n.reach == LINE {
                "line".to_string()
            } else {
                n.reach.to_string()
            },
            n.taps,
            share(t[0].wins, t[0].kos),
            share(t[1].wins, t[1].kos),
            ws,
            100.0 * stall_share(t),
            100.0 * early_share(t),
            100.0 * fit_share(t),
        );
    }
    let window = clock(bars).ko_turns();
    for (k, name) in ["one on one", "squads of 3"].iter().enumerate() {
        let total: u32 = p.hist[k].values().sum();
        let line: Vec<String> = p.hist[k]
            .iter()
            .map(|(turn, c)| {
                let label = if *turn == 0 {
                    "none".to_string()
                } else {
                    turn.to_string()
                };
                format!("{label}:{:.1}", 100.0 * f64::from(*c) / f64::from(total))
            })
            .collect();
        println!(
            "K.O. turn % ({name}, window {window:?}, mean turns played {:.1}): {}",
            p.turns[k] as f64 / f64::from(total),
            line.join(" ")
        );
    }
    let shares: Vec<f64> = p.tally.iter().map(win_share).collect();
    let fits: Vec<f64> = p.tally.iter().map(fit_share).collect();
    let min = |v: &[f64]| v.iter().copied().fold(f64::INFINITY, f64::min);
    let max = |v: &[f64]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let outside = shares.iter().filter(|s| !(0.40..=0.60).contains(*s)).count();
    let unfit = fits.iter().filter(|&&f| f < 0.01).count();
    println!(
        "win share {:.2}..{:.2} ({outside} outside 40-60%); own fit share {:.1}%..{:.1}% ({unfit} under 1%)",
        min(&shares),
        max(&shares),
        100.0 * min(&fits),
        100.0 * max(&fits)
    );
}

/// One line of the final report: bars, setting, window share, fit share, no-K.O. share, why window matches miss.
type Row = (u32, String, f64, f64, f64, String);

/// The own fit share under which a fighter in the win-share band moves for pace (ruling 28's re-tune: 2.5 percent,
/// so the fastest killers slow down and the slowest 4-fighter settings keep their fits).
const PACE_FIT: f64 = 0.025;

/// The settings of the final report.
const REPORT_BARS: [u32; 4] = [24, 30, 36, 44];

#[derive(Clone, Copy, Debug)]
enum Setting {
    Duel,
    Squads(usize),
    Pairs,
    FreeForAll(usize),
}

const SETTINGS: [Setting; 7] = [
    Setting::Duel,
    Setting::Squads(2),
    Setting::Squads(3),
    Setting::Squads(4),
    Setting::Pairs,
    Setting::FreeForAll(4),
    Setting::FreeForAll(6),
];

impl Setting {
    fn name(self) -> String {
        match self {
            Setting::Duel => "one on one".into(),
            Setting::Squads(k) => format!("squads of {k}"),
            Setting::Pairs => "mixed pairs".into(),
            Setting::FreeForAll(k) => format!("free for all {k}"),
        }
    }

    /// Its kind and sides, fighters drawn from all 49 by `rng` (pairs: same-family partners).
    fn draw(self, rng: &mut Generator) -> (Kind, Vec<Vec<usize>>) {
        let n = KITS.len();
        let distinct = |rng: &mut Generator, k: usize| rng.permutation(n)[..k].to_vec();
        match self {
            Setting::Duel => {
                let p = distinct(rng, 2);
                (Kind::Duel, vec![vec![p[0]], vec![p[1]]])
            }
            Setting::Squads(k) => {
                let p = distinct(rng, 2);
                (Kind::Squads, vec![vec![p[0]; k], vec![p[1]; k]])
            }
            Setting::Pairs => {
                let leads = distinct(rng, 2);
                let mut taken = leads.clone();
                let sides = leads
                    .iter()
                    .map(|&lead| {
                        let family: Vec<usize> = (0..n)
                            .filter(|&j| KITS[j].family == KITS[lead].family && !taken.contains(&j))
                            .collect();
                        let partner = family[rng.choice_index(family.len())];
                        taken.push(partner);
                        vec![lead, partner]
                    })
                    .collect();
                (Kind::Pairs, sides)
            }
            Setting::FreeForAll(k) => (
                Kind::FreeForAll,
                distinct(rng, k).into_iter().map(|f| vec![f]).collect(),
            ),
        }
    }
}

/// The share of matches whose K.O. lands in the window and the share that fit, for each bar count and setting.
fn report(numbers: &[Numbers], samples: u64, only: Option<u32>, over: Over) -> Vec<Row> {
    let kits = roster(numbers);
    let mut jobs = Vec::new();
    for &bars in REPORT_BARS.iter().filter(|&&b| only.is_none_or(|o| o == b)) {
        for (si, &setting) in SETTINGS.iter().enumerate() {
            for i in 0..samples {
                jobs.push((bars, si, setting, i));
            }
        }
    }
    let results = par_map(&jobs, |&(bars, si, setting, i)| {
        let seed = (1u64 << 41) + (u64::from(bars) << 24) + ((si as u64) << 20) + i;
        let (kind, sides) = setting.draw(&mut Generator::new(seed ^ 0x7e57));
        outcome(&run(&setup(kind, &sides, &kits, bars, seed, over), false))
    });
    let mut rows = Vec::new();
    for &bars in REPORT_BARS.iter().filter(|&&b| only.is_none_or(|o| o == b)) {
        for (si, &setting) in SETTINGS.iter().enumerate() {
            let mine: Vec<&Outcome> = jobs
                .iter()
                .zip(&results)
                .filter(|(j, _)| j.0 == bars && j.1 == si)
                .map(|(_, o)| o)
                .collect();
            let total = mine.len() as f64;
            let window = mine.iter().filter(|o| o.checks.window).count() as f64 / total;
            let fit = mine.iter().filter(|o| o.checks.fit()).count() as f64 / total;
            let stall = mine.iter().filter(|o| o.ko_turn.is_none()).count() as f64 / total;
            let w: Vec<&&Outcome> = mine.iter().filter(|o| o.checks.window).collect();
            let of_window = |f: fn(&Checks) -> bool| w.iter().filter(|o| f(&o.checks)).count();
            let mut kos: Vec<u32> = mine.iter().filter_map(|o| o.ko_turn).collect();
            kos.sort_unstable();
            let q = |p: f64| kos.get(((kos.len() as f64 - 1.0) * p) as usize).copied().unwrap_or(0);
            let why = format!(
                "K.O. turn p10/50/90 {}/{}/{} (window {:?}); of {} in window: FT3 {} FT5 {} LC4 {}",
                q(0.1),
                q(0.5),
                q(0.9),
                clock(bars).ko_turns(),
                w.len(),
                of_window(|c| c.ft3),
                of_window(|c| c.ft5),
                of_window(|c| c.lc4)
            );
            rows.push((bars, setting.name(), window, fit, stall, why));
        }
    }
    rows
}

fn print_report(rows: &[Row]) {
    println!("bars  setting           window   fit   no KO");
    for (bars, name, window, fit, stall, why) in rows {
        let flag = if *fit < 0.01 { " <" } else { "  " };
        println!(
            "{bars:>4}  {name:<16} {:>5.1}%  {:>4.1}%  {:>4.0}%{flag}  {why}",
            100.0 * window,
            100.0 * fit,
            100.0 * stall
        );
    }
    println!("fit share (window share) by setting and bars:");
    let bars: Vec<u32> = REPORT_BARS
        .iter()
        .copied()
        .filter(|b| rows.iter().any(|r| r.0 == *b))
        .collect();
    println!(
        "{:<16} {}",
        "",
        bars.iter().map(|b| format!("{b:>12}")).collect::<String>()
    );
    for setting in SETTINGS {
        let cells: String = bars
            .iter()
            .filter_map(|b| rows.iter().find(|r| r.0 == *b && r.1 == setting.name()))
            .map(|r| format!("{:>5.1} ({:>4.1})", 100.0 * r.3, 100.0 * r.2))
            .collect();
        println!("{:<16} {cells}", setting.name());
    }
    let low = rows.iter().filter(|r| r.3 < 0.01).count();
    let min = rows.iter().map(|r| r.3).fold(f64::INFINITY, f64::min);
    println!("fit share at least {:.1}% ({low} settings under 1%)", 100.0 * min);
}

fn main() {
    let o = options();
    set_tuning("{}").expect("the tuner sets the tuning first");
    let mut numbers = read_numbers();
    if !o.report_only {
        let rounds = if o.write { o.rounds } else { 1 };
        // Every fighter's numbers played so far, with the win share they gave.
        let mut tried: Vec<BTreeMap<Numbers, f64>> = vec![BTreeMap::new(); KITS.len()];
        for round in 0..rounds {
            let p = every_pair(&numbers, o.bars, o.seeds, o.over);
            println!("== round {} at {} bars, {} seeds a pair", round + 1, o.bars, o.seeds);
            print_pairs(&p, &numbers, o.bars);
            if !o.write {
                break;
            }
            let mut moved = 0;
            for (i, k) in KITS.iter().enumerate() {
                let t = &p.tally[i];
                let ws = win_share(t);
                tried[i].insert(numbers[i], ws);
                // Win share first; then pace, for a fighter with too few fits of its own: one whose matches stall
                // goes up, one whose K.O.s come far too early goes down.
                let (stall, early) = (stall_share(t), early_share(t));
                let want = if ws < 0.42 {
                    Some((true, false))
                } else if ws > 0.58 {
                    Some((false, false))
                } else if fit_share(t) < PACE_FIT && stall > early && ws < 0.55 {
                    Some((true, true))
                } else if fit_share(t) < PACE_FIT && early > stall && ws > 0.45 {
                    Some((false, true))
                } else {
                    None
                };
                let Some((up, pace)) = want else { continue };
                let Some(next) = step(k, numbers[i], up, pace) else {
                    continue;
                };
                // A step back to numbers already played whose share was out on the other side would only swing
                // back and forth: keep whichever of the two was nearer an even share instead.
                let next = match tried[i].get(&next) {
                    Some(&was) if pace && !(0.40..=0.60).contains(&was) => continue,
                    Some(&was) if (up && was > 0.58) || (!up && was < 0.42) => {
                        if (was - 0.5).abs() < (ws - 0.5).abs() {
                            next
                        } else {
                            continue;
                        }
                    }
                    _ => next,
                };
                numbers[i] = next;
                moved += 1;
            }
            println!("moved {moved} fighters");
            write_numbers(&numbers);
            if moved == 0 {
                break;
            }
        }
        if o.write {
            let p = every_pair(&numbers, o.bars, o.seeds, o.over);
            println!("== after tuning");
            print_pairs(&p, &numbers, o.bars);
        }
    }
    print_report(&report(&numbers, o.samples, o.only_bars, o.over));
}
