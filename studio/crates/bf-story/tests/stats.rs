//! `bf_story::stats` over many fights of the example episode: the same figures on any number of workers, an
//! error in words for a setup the engine refuses, `stats_by` (another game's fights) the same as `stats_until` on
//! boxing's, and the K.O. histogram of a balance step.

mod support;

use std::sync::atomic::AtomicBool;

use bf_story::{BALANCE_SEED0, Halt, KO_HIST_FROM, Outcome, Stats, stats, stats_by, stats_until};

use support::{base, roster, sheet, with_seed};

fn workers() -> usize {
    std::thread::available_parallelism().map_or(1, |n| n.get())
}

#[test]
fn statistics_do_not_depend_on_the_worker_count() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    let run = |workers| stats(&|seed| with_seed(&base, seed), &sheet, 1..61, workers).unwrap();
    let one = run(1);
    assert_eq!(one.n, 60);
    assert_eq!(run(7), one);
    // and they are the pooled outcomes of those fights, one by one
    let rows: Vec<Outcome> = (1..61)
        .map(|seed| Outcome::of(&bf_story::fight(&with_seed(&base, seed), &sheet).unwrap()))
        .collect();
    assert_eq!(Stats::of(&rows).unwrap(), one);
}

#[test]
fn statistics_of_a_setup_the_engine_refuses_are_an_error_in_words() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    let r = stats(
        &|seed| {
            let mut setup = with_seed(&base, seed);
            setup.rules.dt = 0.0;
            setup
        },
        &sheet,
        1..1_000_000,
        7,
    );
    let Err(bf_story::Halt::Failed(words)) = r else {
        panic!("{r:?}");
    };
    assert!(words.starts_with("seed 1: rules.DT: "), "{words}");
    let none = stats(&|seed| with_seed(&base, seed), &sheet, 5..5, 2);
    assert!(matches!(none, Err(bf_story::Halt::Failed(_))), "{none:?}");
}

/// `stats_by` with boxing's fight as the closure is `stats_until`: the same figures, the same refusals in words.
#[test]
fn stats_by_matches_stats_until() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    // seed 30's rules are broken for the second range: both runs end there, in the same words
    let setup = |seed, broken: Option<u64>| {
        let mut setup = with_seed(&base, seed);
        if broken == Some(seed) {
            setup.rules.dt = 0.0;
        }
        setup
    };
    for (seeds, broken, stopped) in [
        (1..61, None, false),
        (BALANCE_SEED0..BALANCE_SEED0 + 40, None, false),
        (1..61, Some(30), false),
        (5..5, None, false),
        (1..61, None, true),
    ] {
        let old = stats_until(
            &|seed| setup(seed, broken),
            &sheet,
            seeds.clone(),
            3,
            &AtomicBool::new(stopped),
        );
        // boxing's fight of a seed, as a game other than boxing hands its own to `stats_by`
        let by = stats_by(
            &|seed| bf_story::fight(&setup(seed, broken), &sheet).map_err(|e| e.to_string()),
            seeds.clone(),
            3,
            &AtomicBool::new(stopped),
        );
        assert_eq!(by, old, "seeds {seeds:?}");
        match (&old, broken, stopped) {
            (Ok(s), None, false) => assert_eq!(s.n as u64, seeds.end - seeds.start),
            (Err(Halt::Failed(words)), Some(_), _) => assert!(words.starts_with("seed 30: rules.DT: "), "{words}"),
            (Err(Halt::Failed(_)), None, false) => assert!(seeds.is_empty()),
            (Err(Halt::Cancelled), _, true) => {}
            _ => panic!("seeds {seeds:?}: {old:?}"),
        }
    }
}

/// The K.O. histogram of a balance step's 400 seeds: at most one count per decided fight, every bin a whole second
/// from 30 s, and most K.O.s inside the 28 seconds it covers.
#[test]
fn the_histogram_counts_ko_seconds_of_400_balance_seeds() {
    let roster = roster();
    let base = base(&roster);
    let seeds = BALANCE_SEED0..BALANCE_SEED0 + 400;
    let s = stats(&|seed| with_seed(&base, seed), &sheet(&base), seeds, workers()).unwrap();
    println!(
        "  K.O.s a second from {KO_HIST_FROM} s: {:?} ({} decided)",
        s.ko_hist, s.decided
    );
    let counted = s.ko_hist.iter().sum::<u32>();
    assert!(counted <= s.decided as u32, "{counted} counted, {} decided", s.decided);
    assert!(
        counted * 10 >= s.decided as u32 * 9,
        "{counted} of {} decided counted",
        s.decided
    );
}
