//! Sets the numbers of `data/tuning.json` again, with test fights on every core: `cargo run --release -p bf-dive
//! --example tune` from `studio` (ten to twenty minutes), then look over what it prints and build once more.
//!
//! It starts from the numbers that are there. Every test fight has drawn fighters, a drawn stage out of all thirteen
//! and a drawn tempo; Home is even. Even: who won more than its fair share hits softer in the next round of test
//! fights, who won less hits harder. Pace: the one at 118 bpm with which half of the fights are over when the video
//! needs it. Slow: how much more pace it takes when all fighters are this one. All of that for every kind of fight and
//! number of fighters. Likes: with all of it set, who wins the most and the least one on one on every stage. The last
//! fights of all are new ones and only show what is left.
//!
//! After many changes at once start with `-- rough` once or twice: more rounds with a few fights each, and larger steps.

use std::collections::BTreeMap;

use bf_core::rng::Generator;
use bf_dive::clock::{Clock, KO_WINDOW};
use bf_dive::kit::KITS;
use bf_dive::lineup::{Kind, Start};
use bf_dive::play::run;
use bf_dive::setup::{Pick, Setup};
use bf_dive::stage::{PLAIN, READY};
use bf_dive::tuning;
use serde::Serialize;

/// How many rounds of test fights every number gets, and how much smaller the steps get from one to the next.
const ROUNDS: (u32, f64) = (6, 0.4);
/// The same after many changes at once.
const ROUGH: (u32, f64) = (14, 0.1);
/// The tempos of the songs, from the slowest to the fastest.
const TEMPOS: (f64, f64) = (94.0, 173.0);

/// The numbers of one kind of fight for one number of fighters, on their way; all of them as logarithms.
struct Numbers {
    kind: Kind,
    heads: usize,
    /// Every fighter's own strength.
    even: Vec<f64>,
    /// How much more pace a fight needs when all its fighters are this one.
    slow: Vec<f64>,
    /// Every stage's pace at 118 bpm; none when it is too small.
    pace: Vec<Option<f64>>,
}

/// One test fight: who was in it, and how it went.
struct Fight {
    stage: usize,
    sides: Vec<Vec<usize>>,
    winner: Option<usize>,
    /// The logarithm of how many times as long as wanted it was.
    late: f64,
}

/// What is written for one kind of fight and number of fighters.
#[derive(Serialize)]
struct Tuned {
    even: BTreeMap<&'static str, f64>,
    slow: BTreeMap<&'static str, f64>,
    pace: BTreeMap<&'static str, f64>,
}

/// The whole file.
#[derive(Serialize)]
struct File {
    numbers: BTreeMap<&'static str, BTreeMap<usize, Tuned>>,
    likes: BTreeMap<&'static str, [[&'static str; 3]; 2]>,
}

/// How many stages there are: the ready ones, then the plain square.
const STAGES: usize = READY.len() + 1;

/// A stage's word in a fight file.
fn stage(k: usize) -> &'static str {
    READY.get(k).map_or(PLAIN, |r| r.key)
}

fn pick(k: usize) -> Pick {
    READY.get(k).map_or(Pick::Plain, |r| Pick::Ready(r.key))
}

/// Draws one test fight and plays it.
fn fight(numbers: &Numbers, seed: u64) -> Fight {
    let mut rng = Generator::new(seed);
    let mut one_of = |n: usize| ((rng.random() * n as f64) as usize).min(n - 1);
    let sides = if numbers.kind == Kind::FreeForAll {
        numbers.heads
    } else {
        2
    };
    let each = numbers.heads / sides;
    let (stage, pace) = std::iter::repeat_with(|| one_of(STAGES))
        .find_map(|k| Some((k, numbers.pace[k]?)))
        .expect("a stage that is large enough");
    // (some teams are squads of one instrument)
    let squads = each > 1 && one_of(4) == 0;
    let clock = Clock::of_tempo(TEMPOS.0 + (TEMPOS.1 - TEMPOS.0) * rng.random());
    let who = rng.permutation(KITS.len());
    let sides: Vec<Vec<usize>> = (0..sides)
        .map(|s| (0..each).map(|i| who[if squads { s } else { s * each + i }]).collect())
        .collect();
    let name = |&k: &usize| KITS[k].key.to_string();
    let names: Vec<Vec<String>> = sides.iter().map(|s| s.iter().map(name).collect()).collect();
    let mut setup = Setup::new(
        numbers.kind,
        &names,
        pick(stage),
        Start::usual(numbers.kind),
        None,
        clock,
        seed,
    )
    .expect("a set-up that is allowed");
    let slow: f64 = sides.iter().flatten().map(|&k| numbers.slow[k]).sum();
    setup.pace = (pace + slow / numbers.heads as f64).exp() * tuning::at_tempo(&clock);
    setup.even = sides.iter().flatten().map(|&k| numbers.even[k].exp()).collect();
    let m = run(&setup);
    let wanted = (KO_WINDOW.0 + KO_WINDOW.1) / 2.0 - clock.bar;
    Fight {
        stage,
        sides,
        winner: m.winner.map(usize::from),
        late: m.t_ko().map_or(1.0, |t| ((t - clock.bar) / wanted).ln()),
    }
}

/// Plays `count` test fights on every core.
fn fights(numbers: &Numbers, from: u64, count: u64) -> Vec<Fight> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    std::thread::scope(|s| {
        let work: Vec<_> = (0..cores)
            .map(|core| {
                let seeds = (from..from + count).skip(core).step_by(cores);
                s.spawn(move || seeds.map(|seed| fight(numbers, seed)).collect::<Vec<_>>())
            })
            .collect();
        let done = work.into_iter().map(|w| w.join().expect("a core's fights"));
        done.flatten().collect()
    })
}

/// The middle one, 0 when there is none.
fn middle(late: impl Iterator<Item = f64>) -> f64 {
    let mut list: Vec<f64> = late.collect();
    list.sort_by(f64::total_cmp);
    list.get(list.len() / 2).copied().unwrap_or(0.0)
}

/// How much more than its fair share every fighter won, in points out of 100, over the fights that `count`.
fn excess(fights: &[Fight], count: impl Fn(&Fight) -> bool) -> Vec<f64> {
    let mut all = vec![(0.0, 0u32); KITS.len()];
    for f in fights.iter().filter(|f| count(f)) {
        let Some(winner) = f.winner else { continue };
        let fair = 1.0 / f.sides.len() as f64;
        for (s, side) in f.sides.iter().enumerate() {
            for &k in side {
                all[k].0 += f64::from(u8::from(s == winner)) - fair;
                all[k].1 += 1;
            }
        }
    }
    all.iter().map(|&(sum, n)| 100.0 * sum / f64::from(n.max(1))).collect()
}

impl Numbers {
    /// The numbers that are in the file now.
    fn now(kind: Kind, heads: usize) -> Numbers {
        let fits = |k: usize| pick(k).map(heads).check(heads).is_ok();
        Numbers {
            kind,
            heads,
            even: KITS.iter().map(|k| tuning::even(kind, heads, k).ln()).collect(),
            slow: KITS.iter().map(|k| tuning::slow(kind, heads, k).ln()).collect(),
            pace: (0..STAGES)
                .map(|k| fits(k).then(|| tuning::pace(kind, stage(k), heads).ln()))
                .collect(),
        }
    }

    /// Takes the next step towards where everybody wins its fair share on time; a smaller one every round.
    fn step(&mut self, fights: &[Fight], round: u32, smaller: f64) {
        let step = 1.0 / (1.0 + smaller * f64::from(round));
        // How much harder it has to hit to win one more of 100, as a logarithm: the more fighters, the less one counts.
        let far = match (self.kind, self.heads) {
            (Kind::Duel, _) => 0.003,
            (Kind::Teams, n) => 0.0018 * n as f64,
            (Kind::FreeForAll, n) => 0.0085 * n as f64 - 0.015,
        };
        for (even, excess) in self.even.iter_mut().zip(excess(fights, |_| true)) {
            *even -= step * far * excess;
        }
        for (k, pace) in self.pace.iter_mut().enumerate() {
            if let Some(pace) = pace {
                *pace += step * middle(fights.iter().filter(|f| f.stage == k).map(|f| f.late));
            }
        }
        for (k, slow) in self.slow.iter_mut().enumerate() {
            let its = fights.iter().filter(|f| f.sides.iter().flatten().any(|&v| v == k));
            *slow += 0.5 * step * self.heads as f64 * middle(its.map(|f| f.late));
        }
        for list in [&mut self.even, &mut self.slow] {
            let mean = list.iter().sum::<f64>() / list.len() as f64;
            list.iter_mut().for_each(|x| *x -= mean);
        }
    }

    /// As the file holds them.
    fn written(&self) -> Tuned {
        let round = |x: f64| (x.exp() * 1000.0).round() / 1000.0;
        let by_kit = |list: &[f64]| KITS.iter().zip(list).map(|(k, &x)| (k.key, round(x))).collect();
        Tuned {
            even: by_kit(&self.even),
            slow: by_kit(&self.slow),
            pace: (0..STAGES)
                .filter_map(|k| Some((stage(k), round(self.pace[k]?))))
                .collect(),
        }
    }
}

/// Prints how far off everybody is, the furthest first.
fn print(fights: &[Fight]) {
    let left = excess(fights, |_| true);
    let mut order: Vec<usize> = (0..KITS.len()).collect();
    order.sort_by(|&a, &b| left[b].abs().total_cmp(&left[a].abs()));
    let worst: Vec<String> = order[..6]
        .iter()
        .map(|&k| format!("{} {:+.1}", KITS[k].key, left[k]))
        .collect();
    let mean = left.iter().map(|x| x.abs()).sum::<f64>() / left.len() as f64;
    let won = fights.iter().filter(|f| f.winner.is_some()).count() as f64 / fights.len() as f64;
    let stages: Vec<f64> = (0..STAGES)
        .map(|k| middle(fights.iter().filter(|f| f.stage == k).map(|f| f.late)).abs())
        .collect();
    println!(
        "  {mean:.1} points off on average, {}; {:.0} of 100 end; stages up to {:.1} of 100 too long or short",
        worst.join(", "),
        100.0 * won,
        100.0 * stages.iter().copied().fold(0.0, f64::max)
    );
}

/// Whom every stage helps the most and the least, one on one.
fn likes(fights: &[Fight]) -> BTreeMap<&'static str, [[&'static str; 3]; 2]> {
    let one = |k: usize| {
        let share = excess(fights, |f| f.stage == k);
        let mut order: Vec<usize> = (0..KITS.len()).collect();
        order.sort_by(|&a, &b| share[b].total_cmp(&share[a]));
        let last = order.len() - 1;
        let (most, least) = ([0, 1, 2].map(|i| order[i]), [0, 1, 2].map(|i| order[last - i]));
        let show = |three: [usize; 3]| three.map(|v| format!("{} {:+.0}", KITS[v].key, share[v])).join(", ");
        println!("  {} likes {}; not {}", stage(k), show(most), show(least));
        (stage(k), [most, least].map(|three| three.map(|v| KITS[v].key)))
    };
    (0..STAGES).map(one).collect()
}

fn main() {
    let rough = std::env::args().any(|a| a == "rough");
    let (rounds, smaller) = if rough { ROUGH } else { ROUNDS };
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/tuning.json");
    let mut file = File {
        numbers: BTreeMap::new(),
        likes: BTreeMap::new(),
    };
    for kind in Kind::ALL {
        for &heads in tuning::heads(kind) {
            println!("{} of {heads}", kind.word());
            let (round, last) = match (rough, kind) {
                (true, Kind::Duel) => (8_000, 40_000),
                (true, _) => (4_000, 4_000),
                (false, Kind::Duel) => (40_000, 300_000),
                (false, _) => (15_000, 30_000),
            };
            let mut numbers = Numbers::now(kind, heads);
            for k in 0..rounds {
                let all = fights(&numbers, u64::from(k + 1) << 32, round);
                print(&all);
                numbers.step(&all, k, smaller);
            }
            let all = fights(&numbers, 0, last);
            println!(" at the end:");
            print(&all);
            if kind == Kind::Duel {
                file.likes = likes(&all);
            }
            file.numbers
                .entry(kind.word())
                .or_default()
                .insert(heads, numbers.written());
        }
    }
    let text = serde_json::to_string_pretty(&file).expect("numbers");
    std::fs::write(path, text + "\n").expect("the file can be written");
    println!("written to {path}");
}
