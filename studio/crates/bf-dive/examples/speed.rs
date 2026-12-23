//! How many fights a second one thread plays: `cargo run --release -p bf-dive --example speed`.
//!
//! Drawn fighters on all twelve ready stages at 118 bpm, about four seconds for every kind of fight.

use std::time::Instant;

use bf_core::rng::Generator;
use bf_dive::clock::Clock;
use bf_dive::kit::KITS;
use bf_dive::lineup::{Kind, Start};
use bf_dive::play::run;
use bf_dive::setup::{Pick, Setup};
use bf_dive::stage::READY;

fn main() {
    let kinds = [
        ("one on one", Kind::Duel, vec![1, 1]),
        ("3 v 3", Kind::Teams, vec![3, 3]),
        ("4 v 4", Kind::Teams, vec![4, 4]),
        ("Free For All of 6", Kind::FreeForAll, vec![1; 6]),
    ];
    for (name, kind, sides) in kinds {
        let mut rng = Generator::new(1);
        let mut setups = Vec::new();
        for seed in 0..240 {
            let mut who = rng.permutation(KITS.len()).into_iter().map(|k| KITS[k].key.to_string());
            let names: Vec<Vec<String>> = sides.iter().map(|&n| who.by_ref().take(n).collect()).collect();
            let pick = Pick::Ready(READY[seed as usize % READY.len()].key);
            let clock = Clock::of_tempo(118.0);
            // (four a side don't fit on the smallest one)
            setups.extend(Setup::new(kind, &names, pick, Start::usual(kind), None, clock, seed));
        }
        let (start, mut fights, mut turns) = (Instant::now(), 0, 0);
        while start.elapsed().as_secs_f64() < 4.0 {
            turns += run(&setups[fights % setups.len()]).turns.len();
            fights += 1;
        }
        let secs = start.elapsed().as_secs_f64();
        println!(
            "{name}: {:.0} fights a second, {:.1} turns each",
            fights as f64 / secs,
            turns as f64 / fights as f64
        );
    }
}
