//! Auto-balance: from no handicap it finds one that makes FLUTE against TROMBONE even, near the kit's hand-tuned
//! 2.0 / 0.40, and gives the same answer for any number of workers. `auto_balance_by` with boxing's fight and target
//! is boxing's balance, and on a made-up game it aims the K.O. figure its target names.

mod support;

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use bf_story::{
    BALANCE_SEED0, BalancePlan, BalanceProgress, BalanceRound, BalanceTarget, Candidate, Halt, KoBy, Story, Verdict,
    auto_balance, auto_balance_by, auto_balance_with, in_band, in_band_for, stats,
};

use support::{base, roster, sheet, with_handicap};

fn quiet(_: BalanceProgress) {}

/// A small plan for the tests that need the method, not the answer: 2 steps a round on 24 fights, 40 to confirm.
const SMALL: BalancePlan = BalancePlan {
    eval_seeds: 24,
    steps: 2,
    confirm_seeds: 40,
};

/// The whole run: 28 evaluations of 400 fights and 3,000 to confirm, 14,200 fights. Release only: about 5 s there
/// on 16 workers, several times that in a debug build.
#[test]
#[cfg_attr(debug_assertions, ignore = "14,200 fights: run with --release")]
fn lands_in_band() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let seen = Mutex::new(Vec::new());
    let started = std::time::Instant::now();
    let r = auto_balance(
        &|h, seed| with_handicap(&base, h, seed),
        &sheet,
        [1.0, 1.0],
        workers,
        &|p| seen.lock().unwrap().push(p),
        &AtomicBool::new(false),
    )
    .unwrap();
    let secs = started.elapsed().as_secs_f64();
    let ratio = r.handicap[0] / r.handicap[1];
    println!(
        "auto-balance from [1.0, 1.0]: handicap {:?} (ratio {ratio:.2}), confirmed on {} fights: FLUTE wins {:.1} % \
         of {} decided, median K.O. {:.2} s, no K.O. {:.1} %, fit rate {:.2} %; 14,200 fights in {secs:.1} s on \
         {workers} workers ({:.0} fights a second)",
        r.handicap,
        r.confirm.n,
        100.0 * r.confirm.win_share,
        r.confirm.decided,
        r.confirm.ko_median,
        100.0 * r.confirm.no_ko_share,
        100.0 * r.confirm.fit_rate,
        14_200.0 / secs,
    );
    assert!(r.in_band, "{:?}", r.confirm);
    assert!(in_band(&r.confirm));
    assert!((0.40..=0.60).contains(&r.confirm.win_share));
    assert!((49.0..=52.0).contains(&r.confirm.ko_median));
    assert!((2.5..=10.0).contains(&ratio), "ratio {ratio}");
    assert_eq!(r.confirm.n, 3_000);
    // rounded to 2 decimals
    for h in r.handicap {
        assert_eq!(h, bf_core::py::round_nd(h, 2));
    }
    // the confirmation is the statistics of the confirmation seeds under that handicap, nothing else
    let again = stats(
        &|seed| with_handicap(&base, r.handicap, seed),
        &sheet,
        BALANCE_SEED0 + 1_000_000..BALANCE_SEED0 + 1_003_000,
        workers,
    )
    .unwrap();
    assert_eq!(again, r.confirm);
    // A, B, A, B, seven steps each, and the progress counts them and the confirmation
    assert_eq!(r.steps.len(), 28);
    for (i, step) in r.steps.iter().enumerate() {
        assert_eq!(step.round, i / 7);
        let what = if (i / 7) % 2 == 0 {
            BalanceRound::Ratio
        } else {
            BalanceRound::Scale
        };
        assert_eq!(step.what, what);
        assert_eq!(step.stats.n, 400);
    }
    let seen = seen.into_inner().unwrap();
    let want: Vec<BalanceProgress> = (1..=29).map(|done| BalanceProgress { done, total: 29 }).collect();
    assert_eq!(seen, want);
}

#[test]
fn same_result_for_any_worker_count() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    let run = |workers| {
        auto_balance_with(
            &SMALL,
            &|h, seed| with_handicap(&base, h, seed),
            &sheet,
            [1.0, 1.0],
            workers,
            &quiet,
            &AtomicBool::new(false),
        )
        .unwrap()
    };
    let one = run(1);
    assert_eq!(one.steps.len(), 8);
    assert_eq!(one.confirm.n, 40);
    assert_eq!(run(7), one);
    assert_eq!(run(16), one);
}

#[test]
fn the_rounds_bisect_the_ratio_then_the_scale() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    // every fight is asked for with the handicap of its step, on the evaluation seeds
    let asked = Mutex::new(Vec::new());
    let r = auto_balance_with(
        &SMALL,
        &|h, seed| {
            asked.lock().unwrap().push((h, seed));
            with_handicap(&base, h, seed)
        },
        &sheet,
        [1.0, 1.0],
        3,
        &quiet,
        &AtomicBool::new(false),
    )
    .unwrap();
    let asked = asked.into_inner().unwrap();
    assert_eq!(asked.len(), 8 * 24 + 40);
    for step in &r.steps {
        let mut seeds: Vec<u64> = asked
            .iter()
            .filter(|(h, s)| *h == step.handicap && *s < BALANCE_SEED0 + 1_000_000)
            .map(|(_, s)| *s)
            .collect();
        seeds.sort_unstable();
        seeds.dedup();
        assert_eq!(seeds, (BALANCE_SEED0..BALANCE_SEED0 + 24).collect::<Vec<_>>());
    }
    let mut confirm: Vec<u64> = asked
        .iter()
        .filter(|(_, s)| *s >= BALANCE_SEED0 + 1_000_000)
        .map(|(_, s)| *s)
        .collect();
    confirm.sort_unstable();
    assert_eq!(
        confirm,
        (BALANCE_SEED0 + 1_000_000..BALANCE_SEED0 + 1_000_040).collect::<Vec<_>>()
    );
    assert!(
        asked
            .iter()
            .filter(|(_, s)| *s >= BALANCE_SEED0 + 1_000_000)
            .all(|(h, _)| *h == r.handicap)
    );

    // the answer is rounded to 2 decimals, and the band is read off its confirmation
    for h in r.handicap {
        assert_eq!(h, bf_core::py::round_nd(h, 2));
    }
    assert_eq!(r.in_band, in_band(&r.confirm));

    // round A, step 1: the middle of [1/8, 8] is a ratio of 1 at the starting scale of 1
    let first = r.steps[0].handicap;
    assert!(
        (first[0] - 1.0).abs() < 1e-12 && (first[1] - 1.0).abs() < 1e-12,
        "{first:?}"
    );
    // round A moves the ratio and keeps the scale: the product of the two handicaps stays 1
    for step in &r.steps[..2] {
        assert_eq!(step.what, BalanceRound::Ratio);
        assert!(
            (step.handicap[0] * step.handicap[1] - 1.0).abs() < 1e-12,
            "{:?}",
            step.handicap
        );
    }
    // step 2 goes the way step 1's win share says: more for the left fighter when it won less than half
    let second = r.steps[1].handicap;
    if r.steps[0].stats.win_share > 0.5 {
        assert!(second[0] < second[1], "{second:?}");
    } else {
        assert!(second[0] > second[1], "{second:?}");
    }
    // round B moves the scale and keeps the ratio round A ended on
    let ratio_b: Vec<f64> = r.steps[2..4].iter().map(|s| s.handicap[0] / s.handicap[1]).collect();
    assert!((ratio_b[0] - ratio_b[1]).abs() < 1e-9 * ratio_b[0], "{ratio_b:?}");
    assert_eq!(r.steps[2].what, BalanceRound::Scale);
    // its first step is the middle of [1/4, 4]: a scale of 1
    let b0 = r.steps[2].handicap;
    assert!((b0[0] * b0[1] - 1.0).abs() < 1e-12, "{b0:?}");
    // and its second step goes the way the median K.O. says: more damage when the fights ran long
    let b1 = r.steps[3].handicap;
    if r.steps[2].stats.ko_median > 50.5 {
        assert!(b1[0] * b1[1] > 1.0, "{b1:?}");
    } else {
        assert!(b1[0] * b1[1] < 1.0, "{b1:?}");
    }
}

#[test]
fn balance_can_be_cancelled() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    // before it starts
    let fought = AtomicUsize::new(0);
    let r = auto_balance(
        &|h, seed| {
            fought.fetch_add(1, Ordering::SeqCst);
            with_handicap(&base, h, seed)
        },
        &sheet,
        [1.0, 1.0],
        7,
        &quiet,
        &AtomicBool::new(true),
    );
    assert_eq!(r, Err(Halt::Cancelled));
    assert_eq!(fought.load(Ordering::SeqCst), 0);
    // on the way: it stops within a few fights, not at the end of the evaluation
    let cancel = AtomicBool::new(false);
    let fought = AtomicUsize::new(0);
    let r = auto_balance(
        &|h, seed| {
            if fought.fetch_add(1, Ordering::SeqCst) == 30 {
                cancel.store(true, Ordering::SeqCst);
            }
            with_handicap(&base, h, seed)
        },
        &sheet,
        [1.0, 1.0],
        7,
        &quiet,
        &cancel,
    );
    assert_eq!(r, Err(Halt::Cancelled));
    let fought = fought.load(Ordering::SeqCst);
    assert!(fought <= 31 + 7, "{fought} fights were started");
}

#[test]
fn a_handicap_the_engine_refuses_is_said_once_in_words() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    // a start that is no handicap
    for start in [[0.0, 1.0], [1.0, -2.0], [f64::NAN, 1.0], [1.0, f64::INFINITY]] {
        let fought = AtomicUsize::new(0);
        let r = auto_balance(
            &|h, seed| {
                fought.fetch_add(1, Ordering::SeqCst);
                with_handicap(&base, h, seed)
            },
            &sheet,
            start,
            2,
            &quiet,
            &AtomicBool::new(false),
        );
        let Err(Halt::Failed(words)) = r else {
            panic!("{start:?}: {r:?}");
        };
        assert!(words.contains("handicap"), "{words}");
        assert_eq!(fought.load(Ordering::SeqCst), 0);
    }
    // rules the engine cannot run: said after the first fight, not after 14,200
    let fought = AtomicUsize::new(0);
    let r = auto_balance(
        &|h, seed| {
            fought.fetch_add(1, Ordering::SeqCst);
            let mut setup = with_handicap(&base, h, seed);
            setup.rules.dt = -1.0;
            setup
        },
        &sheet,
        [1.0, 1.0],
        7,
        &quiet,
        &AtomicBool::new(false),
    );
    let Err(Halt::Failed(words)) = r else {
        panic!("{r:?}");
    };
    assert!(
        words.starts_with(&format!("seed {BALANCE_SEED0}: rules.DT: ")),
        "{words}"
    );
    assert!(fought.load(Ordering::SeqCst) <= 4 * 7);
}

/// `auto_balance_by` with boxing's target and boxing's fight as the closure is `auto_balance_with`: the same handicap,
/// confirmation, band and steps, the same progress, the same refusals in words.
#[test]
fn auto_balance_by_matches_auto_balance() {
    let roster = roster();
    let base = base(&roster);
    let sheet = sheet(&base);
    // the second run's rules are broken: both end at the first fight, in the same words
    let setup = |h, seed, broken: bool| {
        let mut setup = with_handicap(&base, h, seed);
        if broken {
            setup.rules.dt = -1.0;
        }
        setup
    };
    for (start, broken, stopped) in [
        ([2.0, 0.4], false, false),
        ([1.0, 1.0], true, false),
        ([0.0, 1.0], false, false),
        ([1.0, 1.0], false, true),
    ] {
        let heard = Mutex::new(Vec::new());
        let old = auto_balance_with(
            &SMALL,
            &|h, seed| setup(h, seed, broken),
            &sheet,
            start,
            3,
            &|p| heard.lock().unwrap().push(p),
            &AtomicBool::new(stopped),
        );
        let old_heard = std::mem::take(&mut *heard.lock().unwrap());
        // boxing's fight of a seed under a handicap, as a game other than boxing hands its own to `auto_balance_by`
        let by = auto_balance_by(
            &SMALL,
            &BalanceTarget::BOXING,
            &|h, seed| bf_story::fight(&setup(h, seed, broken), &sheet).map_err(|e| e.to_string()),
            start,
            3,
            &|p| heard.lock().unwrap().push(p),
            &AtomicBool::new(stopped),
        );
        assert_eq!(by, old, "{start:?}");
        assert_eq!(heard.into_inner().unwrap(), old_heard, "{start:?}");
        match &old {
            Ok(r) => assert_eq!((r.steps.len(), r.confirm.n, old_heard.len()), (8, 40, 9)),
            Err(Halt::Failed(words)) if broken => assert!(
                words.starts_with(&format!("seed {BALANCE_SEED0}: rules.DT: ")),
                "{words}"
            ),
            Err(Halt::Failed(words)) => assert!(words.contains("handicap"), "{words}"),
            Err(Halt::Cancelled) => assert!(stopped),
        }
    }
}

/// A made-up game with no engine, for the closure: under handicap `h` (scale `s`, ratio `r`), the fight of `seed`
/// ends by K.O. at `(40 + 30 u) / s` seconds, unless that is past 61 s: then time runs out, with no K.O. and no
/// winner. A decided fight goes to the left side when `v < r / (1 + r)`, so the fair ratio is 1. (`u` and `v` are
/// two numbers in [0, 1) drawn from the seed.) At a scale of 1, 30 % of its fights run out of time.
fn made_up(h: [f64; 2], seed: u64) -> Result<Candidate, String> {
    // splitmix64's output, as a number in [0, 1)
    let draw = |k: u64| {
        let mut z = seed.wrapping_mul(2).wrapping_add(k).wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    };
    let (s, r) = ((h[0] * h[1]).sqrt(), h[0] / h[1]);
    let t = (40.0 + 30.0 * draw(0)) / s;
    let (winner, t_ko) = if t > 61.0 {
        (None, None)
    } else {
        (Some(usize::from(draw(1) >= r / (1.0 + r))), Some(t))
    };
    Ok(Candidate {
        seed,
        story: Story {
            seed,
            winner,
            t_ko,
            lead_changes: 0,
            lc_t: vec![],
            winner_hp: 0.0,
            firsts: vec![],
            caps: vec![],
            max_gap: 0.0,
            lows: vec![],
            lead: vec![],
            turns: vec![],
        },
        verdict: Verdict {
            fits: t_ko.is_some_and(|t| (49.0..=53.0).contains(&t)),
            score: 0.0,
            misses: vec![],
        },
    })
}

/// Round B aims the figure the target names. By the median, the made-up game balances at a scale of about 1.09
/// (55 / 50.5), where 12 % of its fights still run out of time; by the mean, each of those counts as a K.O. at
/// `NO_KO_T` (99 s, late), so the same aim needs a higher scale (about 1.13) and far fewer fights run out of time. The
/// win share is of the decided fights alone in both: a fight with no winner is neither a win nor a loss.
#[test]
fn a_target_by_the_mean_counts_a_fight_with_no_ko_as_late() {
    let plan = BalancePlan {
        eval_seeds: 2_000,
        steps: 10,
        confirm_seeds: 4_000,
    };
    let by_median = BalanceTarget {
        ko: 50.5,
        ..BalanceTarget::BOXING
    };
    let by_mean = BalanceTarget {
        ko_by: KoBy::Mean,
        ..by_median
    };
    let run = |target: &BalanceTarget| {
        auto_balance_by(&plan, target, &made_up, [1.0, 1.0], 4, &quiet, &AtomicBool::new(false)).unwrap()
    };
    let (median, mean) = (run(&by_median), run(&by_mean));
    let scale = |h: [f64; 2]| (h[0] * h[1]).sqrt();
    println!(
        "made up: by the median {:?} (scale {:.3}): median {:.2} s, mean {:.2} s, no K.O. {:.1} %; by the mean {:?} \
         (scale {:.3}): median {:.2} s, mean {:.2} s, no K.O. {:.1} %",
        median.handicap,
        scale(median.handicap),
        median.confirm.ko_median,
        median.confirm.ko_mean,
        100.0 * median.confirm.no_ko_share,
        mean.handicap,
        scale(mean.handicap),
        mean.confirm.ko_median,
        mean.confirm.ko_mean,
        100.0 * mean.confirm.no_ko_share,
    );
    // each run lands its own figure on 50.5 s (the mean is steep here: the handicap's rounding to 2 decimals alone
    // can move it by 0.6 s), and its band reads that figure
    assert!((median.confirm.ko_median - 50.5).abs() < 1.0, "{:?}", median.confirm);
    assert!((mean.confirm.ko_mean - 50.5).abs() < 1.5, "{:?}", mean.confirm);
    assert!(median.in_band && mean.in_band);
    assert_eq!(median.in_band, in_band_for(&median.confirm, &by_median));
    assert_eq!(mean.in_band, in_band_for(&mean.confirm, &by_mean));
    // the fights that ran out of time make the median's answer late by the mean: the mean's answer hits harder
    assert!(median.confirm.ko_mean > 53.0, "{:?}", median.confirm);
    assert!(!in_band_for(&median.confirm, &by_mean));
    assert!(
        scale(mean.handicap) > 1.02 * scale(median.handicap),
        "{median:?}\n{mean:?}"
    );
    assert!(median.confirm.no_ko_share > 0.08 && mean.confirm.no_ko_share < 0.07);
    // round B's steps went the way the mean said: up when the fights came late by it
    let b: Vec<_> = mean.steps.iter().filter(|s| s.what == BalanceRound::Scale).collect();
    for w in b.windows(2).filter(|w| w[0].round == w[1].round) {
        let up = scale(w[1].handicap) > scale(w[0].handicap);
        assert_eq!(
            up,
            w[0].stats.ko_mean >= 50.5,
            "{:?} then {:?}",
            w[0].handicap,
            w[1].handicap
        );
    }
    // the win share counts the decided fights alone, and the fair ratio of 1 is found either way
    let confirm: Vec<Candidate> = (0..4_000)
        .map(|i| made_up(mean.handicap, BALANCE_SEED0 + 1_000_000 + i).unwrap())
        .collect();
    let decided = confirm.iter().filter(|c| c.story.winner.is_some()).count();
    let left = confirm.iter().filter(|c| c.story.winner == Some(0)).count();
    assert_eq!(mean.confirm.decided, decided);
    assert_eq!(mean.confirm.win_share, left as f64 / decided as f64);
    for r in [&median, &mean] {
        let ratio = r.handicap[0] / r.handicap[1];
        assert!((0.85..=1.15).contains(&ratio), "{:?}", r.handicap);
    }
}

/// A target with its own time for a fight with no K.O. (Bar Fight's: the video's end, 61 s) aims the mean of the K.O.
/// times with each such fight at that time. On the made-up game a fight out of time then weighs less than at the stats'
/// 99 s, so the same aim takes a lower scale and leaves more fights out of time (about 13 % against 5 %); the figure the
/// band reads is the mean of the confirmation's own times, out of time at 61 s.
#[test]
fn a_target_with_its_own_no_ko_time_aims_the_mean_of_it() {
    let plan = BalancePlan {
        eval_seeds: 2_000,
        steps: 10,
        confirm_seeds: 4_000,
    };
    let at_99 = BalanceTarget {
        ko: 50.5,
        ko_by: KoBy::Mean,
        ..BalanceTarget::BOXING
    };
    let at_61 = BalanceTarget {
        no_ko: Some(61.0),
        ..at_99
    };
    let run = |target: &BalanceTarget| {
        auto_balance_by(&plan, target, &made_up, [1.0, 1.0], 4, &quiet, &AtomicBool::new(false)).unwrap()
    };
    let (late, end) = (run(&at_99), run(&at_61));
    let scale = |h: [f64; 2]| (h[0] * h[1]).sqrt();
    println!(
        "made up, by the mean: out of time at 99 s {:?} (scale {:.3}), no K.O. {:.1} %; at 61 s {:?} (scale {:.3}): \
         mean {:.2} s, no K.O. {:.1} %",
        late.handicap,
        scale(late.handicap),
        100.0 * late.confirm.no_ko_share,
        end.handicap,
        scale(end.handicap),
        at_61.ko_of(&end.confirm),
        100.0 * end.confirm.no_ko_share,
    );
    // the figure the band reads is the mean of the confirmation's times, a fight with no K.O. at 61 s
    let confirm: Vec<Candidate> = (0..4_000)
        .map(|i| made_up(end.handicap, BALANCE_SEED0 + 1_000_000 + i).unwrap())
        .collect();
    let direct = confirm.iter().map(|c| c.story.t_ko.unwrap_or(61.0)).sum::<f64>() / 4_000.0;
    let read = at_61.ko_of(&end.confirm);
    assert!((read - direct).abs() < 1e-9, "{read} against {direct}");
    assert!((read - 50.5).abs() < 1.5, "{:?}", end.confirm);
    assert!(end.in_band);
    assert_eq!(end.in_band, in_band_for(&end.confirm, &at_61));
    // a fight out of time weighs less at 61 s: the aim takes a lower scale and leaves more fights out of time
    assert!(scale(end.handicap) < scale(late.handicap), "{late:?}\n{end:?}");
    assert!(
        end.confirm.no_ko_share > 0.08 && late.confirm.no_ko_share < 0.07,
        "{:?}\n{:?}",
        late.confirm,
        end.confirm
    );
    // round B's steps went the way the target's own figure said
    let b: Vec<_> = end.steps.iter().filter(|s| s.what == BalanceRound::Scale).collect();
    for w in b.windows(2).filter(|w| w[0].round == w[1].round) {
        let up = scale(w[1].handicap) > scale(w[0].handicap);
        assert_eq!(
            up,
            at_61.ko_of(&w[0].stats) >= 50.5,
            "{:?} then {:?}",
            w[0].handicap,
            w[1].handicap
        );
    }
}
