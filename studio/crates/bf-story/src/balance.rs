//! Auto-balance: the handicap that makes a pairing even.
//!
//! The kit has no such search. `projects/ballfight/kit/tuning.py` fights a grid of handicaps a person typed and
//! prints each cell's figures ("Aim: 40-60 % wins, ~50 s median K.O."), and the person picks a cell. This does the
//! picking: the figures are the kit's ([`crate::stats`]), the aim is the kit's, the search is the Studio's.
//!
//! The two handicaps are written as a scale `s` and a ratio `r`: `(s * sqrt(r), s / sqrt(r))`. The ratio decides
//! who wins (the left fighter hits harder as `r` grows), the scale decides how long a fight lasts (everybody hits
//! harder as `s` grows). Each is found by halving an interval of its logarithm:
//!
//! - round A: `ln r` in `[ln 1/8, ln 8]`, for a win share of 50 %;
//! - round B: `ln s` in `[ln 1/4, ln 4]`, for a median K.O. at 50.5 s (a fight with no K.O. counts as 99 s).
//!
//! A, B, A, B, seven steps each; a round starts from its whole interval again, so a poor first round (the scale it
//! ran at was a guess) is put right by the second. Every step fights the same 400 seeds, so two handicaps are told
//! apart by the fights and not by the luck of their seeds. The result is rounded to 2 decimals and measured once
//! more on 3,000 seeds that no step saw.
//!
//! Those are boxing's aims ([`BalanceTarget::BOXING`]). [`auto_balance_by`] balances any game the same way: it
//! takes the game's fight of a seed under a handicap as a closure and the game's own [`BalanceTarget`], whose K.O.
//! figure may be the mean instead of the median ([`KoBy`]), whose search may run more rounds
//! ([`BalanceTarget::rounds`]) and may report the measured handicap nearest the middle of the band instead of the
//! middle of the last bracket ([`Pick`]); [`auto_balance`] and [`auto_balance_with`] are boxing's.
//!
//! Balance seeds start at `1 << 40`: the seed search counts up from 1 and never comes near them, so a handicap is
//! never tuned on the fight that is then shown.

use std::cell::Cell;
use std::sync::atomic::AtomicBool;

use bf_core::dmath;
use bf_core::py::round_nd;
use bf_sim::Setup;

use crate::score::BeatSheet;
use crate::search::{Candidate, Halt, fight_of};
use crate::stats::{NO_KO_T, Stats, stats_by};

/// The first balance seed.
pub const BALANCE_SEED0: u64 = 1 << 40;
/// The confirmation's first seed is this far above [`BALANCE_SEED0`].
pub const CONFIRM_OFFSET: u64 = 1_000_000;
/// Round A aims at this share of wins for the left fighter (boxing's, [`BalanceTarget::BOXING`]).
pub const TARGET_WIN_SHARE: f64 = 0.5;
/// Round B aims at this median K.O. time, in seconds on the video clock (boxing's).
pub const TARGET_KO: f64 = 50.5;
/// The ratio between the two handicaps is looked for between 1 / this and this.
pub const RATIO_SPAN: f64 = 8.0;
/// The scale of the two handicaps is looked for between 1 / this and this.
pub const SCALE_SPAN: f64 = 4.0;
/// Boxing's rounds: A, B, A, B ([`BalanceTarget::rounds`]).
pub const ROUNDS: usize = 4;
/// In boxing's band: the left fighter wins this share of the decided fights ...
pub const BAND_WIN_SHARE: (f64, f64) = (0.40, 0.60);
/// ... and the median K.O. comes in this window, in seconds.
pub const BAND_KO: (f64, f64) = (49.0, 52.0);

/// How much work a balance run does. The default is the Studio's; tests of the method use a smaller one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalancePlan {
    /// Fights per step: the seeds `BALANCE_SEED0..BALANCE_SEED0 + eval_seeds`, the same for every step (400).
    pub eval_seeds: u64,
    /// Halvings per round (7: the ratio is then known to 3 %, the scale to 2 %).
    pub steps: usize,
    /// Fights of the confirmation: the seeds from `BALANCE_SEED0 + CONFIRM_OFFSET` (3,000).
    pub confirm_seeds: u64,
}

impl Default for BalancePlan {
    fn default() -> BalancePlan {
        BalancePlan {
            eval_seeds: 400,
            steps: 7,
            confirm_seeds: 3_000,
        }
    }
}

/// Which K.O. figure of a set of fights round B aims and the band reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KoBy {
    /// The median K.O. time, [`Stats::ko_median`]: boxing's, as the kit reads its fights.
    Median,
    /// The mean K.O. time, [`Stats::ko_mean`]: for a game whose K.O.s land only at a few set times, where the
    /// median jumps from one of them to the next as the scale moves and the mean moves with every fight.
    Mean,
}

/// Which handicap a balance reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// The middle of the last round's last bracket, rounded to 2 decimals (boxing's).
    Midpoint,
    /// The measured handicap nearest the middle of the band, rounded to 2 decimals and measured again (Bar Fight's:
    /// its response has steps, and a bracket's middle may lie across one).
    BestMeasured,
}

/// What a balance run aims at, and the band its answer is judged by: a game's own numbers.
///
/// Every figure is the [`Stats`]'s, whatever the game, and two of their rules decide how a fight that runs out of
/// time counts:
///
/// - the win share is of the decided fights alone: a fight with no winner is neither a win nor a loss for either
///   side ([`Stats::win_share`]);
/// - in the K.O. figure, by the median or by the mean, a fight with no K.O. counts as a K.O. at
///   [`NO_KO_T`] (99 s), or in the mean at the target's own time for it ([`BalanceTarget::no_ko`]): late either way,
///   so round B raises the scale for a pairing whose fights often run out of time.
///
/// Both rules are boxing's (the kit's) as they always were; a target can only move the time a fight with no K.O.
/// counts at in the mean.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BalanceTarget {
    /// Round A aims at this share of the decided fights for the left side (boxing: half).
    pub win_share: f64,
    /// Round B aims the K.O. figure ([`BalanceTarget::ko_by`]) at this time, in seconds on the video clock (boxing:
    /// 50.5 s).
    pub ko: f64,
    /// Which K.O. figure round B aims and the band reads (boxing: the median).
    pub ko_by: KoBy,
    /// In the band: the left side wins this share of the decided fights, both ends included (boxing: 40 to 60 %)
    /// ...
    pub band_win: (f64, f64),
    /// ... and the K.O. figure comes in this window, in seconds, both ends included (boxing: 49 to 52 s).
    pub band_ko: (f64, f64),
    /// When a fight with no K.O. counts as a K.O. in the mean ([`KoBy::Mean`]), in seconds: `None` for the stats'
    /// own [`NO_KO_T`] (99 s; boxing's). The median is read as the stats give it, whatever this is.
    ///
    /// It is read off the stats as they are ([`BalanceTarget::ko_of`]): the share of fights with no winner
    /// ([`Stats::no_ko_share`]) moves from [`NO_KO_T`] to this time. So a game whose target sets it gives a fight a
    /// K.O. time exactly when it gives it a winner, as boxing and Bar Fight do.
    pub no_ko: Option<f64>,
    /// How many rounds the search runs, A B A B ... (boxing: [`ROUNDS`]).
    pub rounds: usize,
    /// Which handicap the search reports (boxing: [`Pick::Midpoint`]).
    pub pick: Pick,
}

impl BalanceTarget {
    /// Boxing's target, the kit's aim: half the wins and a median K.O. at 50.5 s, in the band at 40 to 60 % and 49
    /// to 52 s ([`TARGET_WIN_SHARE`], [`TARGET_KO`], [`BAND_WIN_SHARE`], [`BAND_KO`]); a fight with no K.O. counts at
    /// the stats' own [`NO_KO_T`]. Its search runs four rounds and reports the middle of the last bracket.
    pub const BOXING: BalanceTarget = BalanceTarget {
        win_share: TARGET_WIN_SHARE,
        ko: TARGET_KO,
        ko_by: KoBy::Median,
        band_win: BAND_WIN_SHARE,
        band_ko: BAND_KO,
        no_ko: None,
        rounds: ROUNDS,
        pick: Pick::Midpoint,
    };

    /// The K.O. figure of `stats` that this target aims round B at and its band reads: the median, or the mean with
    /// each fight with no K.O. counted at [`BalanceTarget::no_ko`] where it is set. What a balance's figures are shown
    /// by, next to [`BalanceTarget::ko`].
    pub fn ko_of(&self, stats: &Stats) -> f64 {
        match (self.ko_by, self.no_ko) {
            (KoBy::Median, _) => stats.ko_median,
            (KoBy::Mean, None) => stats.ko_mean,
            // each fight with no K.O. moves from NO_KO_T to `t`: its share of the sum, moved
            (KoBy::Mean, Some(t)) => stats.ko_mean - stats.no_ko_share * (NO_KO_T - t),
        }
    }
}

/// What a round looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BalanceRound {
    /// Round A: the ratio between the handicaps, for the win share.
    Ratio,
    /// Round B: their common scale, for the K.O. time (the target's figure: boxing's is the median).
    Scale,
}

/// One step of a round: a handicap that was tried and the figures of its fights.
#[derive(Clone, Debug, PartialEq)]
pub struct BalanceStep {
    /// The round, from 0: A, B, A, B.
    pub round: usize,
    /// What the round looks for.
    pub what: BalanceRound,
    /// The handicap that was tried (not rounded).
    pub handicap: [f64; 2],
    /// The figures of its fights on the evaluation seeds.
    pub stats: Stats,
}

/// How far a balance run has got: `done` of `total` measurements (every step, then the pick's own
/// ([`Pick::BestMeasured`]: six at most), then the confirmation: 29 for boxing with the Studio's plan, 49 for Bar
/// Fight). A pick's measurement that is not needed counts as done, so the confirmation is always `total`. Given to
/// the progress callback after each one, on the caller's thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BalanceProgress {
    pub done: usize,
    pub total: usize,
}

/// What a balance run found.
#[derive(Clone, Debug, PartialEq)]
pub struct BalanceResult {
    /// The handicap, left fighter first, rounded to 2 decimals.
    pub handicap: [f64; 2],
    /// The figures of that handicap on the confirmation seeds.
    pub confirm: Stats,
    /// Whether the confirmation is in the target's band ([`in_band_for`]; boxing's: [`in_band`]).
    pub in_band: bool,
    /// Every step, in the order it was made.
    pub steps: Vec<BalanceStep>,
}

/// Whether a pairing is balanced for boxing: the left fighter wins 40 to 60 % of the decided fights and the median
/// K.O. comes between 49 and 52 s (both ends included). [`in_band_for`] with [`BalanceTarget::BOXING`].
pub fn in_band(stats: &Stats) -> bool {
    in_band_for(stats, &BalanceTarget::BOXING)
}

/// Whether a pairing is balanced for a target: the left side wins a share of the decided fights in its `band_win`
/// and the K.O. figure it reads ([`BalanceTarget::ko_by`]) comes in its `band_ko` (both ends included; a figure that
/// is not a number is out).
pub fn in_band_for(stats: &Stats, target: &BalanceTarget) -> bool {
    let ko = target.ko_of(stats);
    (target.band_win.0 <= stats.win_share && stats.win_share <= target.band_win.1)
        && (target.band_ko.0 <= ko && ko <= target.band_ko.1)
}

/// The handicap of a ratio and a scale, both as logarithms: `(s * sqrt(r), s / sqrt(r))`.
fn handicap(ln_r: f64, ln_s: f64) -> [f64; 2] {
    let root = dmath::exp(ln_r).sqrt();
    let s = dmath::exp(ln_s);
    [s * root, s / root]
}

/// Finds the handicap that balances a pairing, starting from `start`, with the Studio's plan (28 steps of 400
/// fights and a confirmation of 3,000: 14,200 fights).
///
/// `setup_for` gives the fight of a seed under a handicap (left fighter first). The handicap is the ONLY thing it
/// may change from one call to the next: it is the rules' damage handicap (`rules.dmg_side`), the one lever a
/// pairing has. The fighters, their roster numbers and every other rule stay as they are; a fight is never edited
/// to make it even. `progress` hears of every
/// measurement. `cancel` is tested before every fight; a run that was stopped is `Halt::Cancelled` and gives
/// nothing. A handicap or a set-up the engine refuses, or a fight that broke off, is `Halt::Failed` with the seed
/// and the reason, said once (the first fight of the first step already says it).
///
/// The result does not depend on `workers` (0 counts as 1).
///
/// Boxing's balance: [`auto_balance_by`] with [`BalanceTarget::BOXING`], the engine's fights judged against `sheet`.
pub fn auto_balance<'a>(
    setup_for: &(dyn Fn([f64; 2], u64) -> Setup<'a> + Sync),
    sheet: &BeatSheet,
    start: [f64; 2],
    workers: usize,
    progress: &(dyn Fn(BalanceProgress) + Sync),
    cancel: &AtomicBool,
) -> Result<BalanceResult, Halt> {
    auto_balance_with(
        &BalancePlan::default(),
        setup_for,
        sheet,
        start,
        workers,
        progress,
        cancel,
    )
}

/// [`auto_balance`] with another plan.
///
/// Of `start` only the scale is used (the square root of the two handicaps' product): round A looks for the ratio
/// over its whole interval at that scale, wherever the ratio started.
pub fn auto_balance_with<'a>(
    plan: &BalancePlan,
    setup_for: &(dyn Fn([f64; 2], u64) -> Setup<'a> + Sync),
    sheet: &BeatSheet,
    start: [f64; 2],
    workers: usize,
    progress: &(dyn Fn(BalanceProgress) + Sync),
    cancel: &AtomicBool,
) -> Result<BalanceResult, Halt> {
    auto_balance_by(
        plan,
        &BalanceTarget::BOXING,
        &|h, seed| fight_of(&|s| setup_for(h, s), sheet, seed),
        start,
        workers,
        progress,
        cancel,
    )
}

/// Finds the handicap that balances a pairing of any game for `target`, starting from `start`, with `plan`.
///
/// `fight` gives the fight of a seed under a handicap (left side first), read and judged, or why it cannot be
/// fought, as for [`crate::search_by`]. The handicap is the ONLY thing it may change from one call to the next: it
/// is the game's damage handicap, the one lever a pairing has; everything else about the fight stays as it is, and
/// a fight is never edited to make it even. Round A aims the win share at `target.win_share`, round B the K.O. figure
/// `target.ko_by` names at `target.ko`, and the answer is in the band when its confirmation is in the target's
/// ([`in_band_for`]).
///
/// The search runs `target.rounds` rounds, A B A B ..., and reports the handicap `target.pick` names: the middle of
/// the last bracket ([`Pick::Midpoint`]), or the handicap measured nearest the middle of the band, the middle of the
/// last bracket included ([`Pick::BestMeasured`]). That one is rounded to 2 decimals and measured again; when the
/// rounding leaves the band, the other ways to round it to cents are measured and the nearest is kept. These
/// measurements fight the steps' seeds and are not steps; on a tie the middle of the last bracket wins, then the
/// earliest step, then the first rounding measured.
///
/// Of `start` only the scale is used (the square root of the two handicaps' product): round A looks for the ratio
/// over its whole interval at that scale, wherever the ratio started.
///
/// `progress` hears of every measurement. `cancel` is tested before every fight; a run that was stopped is
/// `Halt::Cancelled` and gives nothing. A start that is no handicap, a fight that cannot be fought or one that broke
/// off, is `Halt::Failed` with the reason (and the seed), said once (the first fight of the first step already says
/// it).
///
/// The result does not depend on `workers` (0 counts as 1).
pub fn auto_balance_by(
    plan: &BalancePlan,
    target: &BalanceTarget,
    fight: &(dyn Fn([f64; 2], u64) -> Result<Candidate, String> + Sync),
    start: [f64; 2],
    workers: usize,
    progress: &(dyn Fn(BalanceProgress) + Sync),
    cancel: &AtomicBool,
) -> Result<BalanceResult, Halt> {
    if !start.iter().all(|h| h.is_finite() && *h > 0.0) {
        return Err(Halt::Failed(format!(
            "handicap: {start:?} cannot be balanced from (each fighter's handicap is a number above 0)"
        )));
    }
    let total = target.rounds * plan.steps
        + 1
        + match target.pick {
            Pick::Midpoint => 0,
            // the middle of the last bracket, its rounding and up to four other roundings
            Pick::BestMeasured => 6,
        };
    let done = Cell::new(0);
    let measure = |h: [f64; 2], from: u64, n: u64| -> Result<Stats, Halt> {
        let got = stats_by(&|seed| fight(h, seed), from..from + n, workers, cancel)?;
        done.set(done.get() + 1);
        progress(BalanceProgress {
            done: done.get(),
            total,
        });
        Ok(got)
    };

    // where the search stands: the logarithms of the ratio and of the scale (round A finds its own ratio first)
    let (mut ln_r, mut ln_s) = (0.0, dmath::ln((start[0] * start[1]).sqrt()));
    let mut steps = Vec::with_capacity(target.rounds * plan.steps);
    for round in 0..target.rounds {
        let what = if round % 2 == 0 {
            BalanceRound::Ratio
        } else {
            BalanceRound::Scale
        };
        let span = match what {
            BalanceRound::Ratio => RATIO_SPAN,
            BalanceRound::Scale => SCALE_SPAN,
        };
        let (mut lo, mut hi) = (dmath::ln(1.0 / span), dmath::ln(span));
        for _ in 0..plan.steps {
            let mid = (lo + hi) / 2.0;
            let tried = match what {
                BalanceRound::Ratio => handicap(mid, ln_s),
                BalanceRound::Scale => handicap(ln_r, mid),
            };
            let got = measure(tried, BALANCE_SEED0, plan.eval_seeds)?;
            // which half the answer is in: a larger ratio gives the left fighter more wins, a larger scale gives
            // earlier K.O.s
            let too_far = match what {
                BalanceRound::Ratio => got.win_share > target.win_share,
                BalanceRound::Scale => target.ko_of(&got) < target.ko,
            };
            if too_far {
                hi = mid;
            } else {
                lo = mid;
            }
            steps.push(BalanceStep {
                round,
                what,
                handicap: tried,
                stats: got,
            });
        }
        let found = (lo + hi) / 2.0;
        match what {
            BalanceRound::Ratio => ln_r = found,
            BalanceRound::Scale => ln_s = found,
        }
    }
    let exact = handicap(ln_r, ln_s);
    let rounded = match target.pick {
        Pick::Midpoint => [round_nd(exact[0], 2), round_nd(exact[1], 2)],
        Pick::BestMeasured => {
            // how far a measurement is from the band's middle, in half-bands: 1 or less is in the band (a figure
            // that is not a number is as far as can be)
            let off = |s: &Stats| {
                let win = (s.win_share - target.win_share).abs() / ((target.band_win.1 - target.band_win.0) / 2.0);
                let ko = (target.ko_of(s) - target.ko).abs() / ((target.band_ko.1 - target.band_ko.0) / 2.0);
                if win.is_nan() || ko.is_nan() {
                    f64::INFINITY
                } else {
                    win.max(ko)
                }
            };
            let mid = measure(exact, BALANCE_SEED0, plan.eval_seeds)?;
            let mut best = (off(&mid), exact);
            for step in &steps {
                let x = off(&step.stats);
                if x < best.0 {
                    best = (x, step.handicap);
                }
            }
            let near = [round_nd(best.1[0], 2), round_nd(best.1[1], 2)];
            let mut pick = (off(&measure(near, BALANCE_SEED0, plan.eval_seeds)?), near);
            // the four other roundings that `total` counts: each one not measured is done all the same
            let mut skipped = 4;
            if pick.0 > 1.0 {
                // the rounding left the band: try the other ways to round it
                let cent = |x: f64, up: bool| {
                    if up {
                        (x * 100.0).ceil() / 100.0
                    } else {
                        (x * 100.0).floor() / 100.0
                    }
                };
                for (up_a, up_b) in [(false, false), (false, true), (true, false), (true, true)] {
                    let tried = [cent(best.1[0], up_a), cent(best.1[1], up_b)];
                    if tried != near {
                        skipped -= 1;
                        let x = off(&measure(tried, BALANCE_SEED0, plan.eval_seeds)?);
                        if x < pick.0 {
                            pick = (x, tried);
                        }
                    }
                }
            }
            done.set(done.get() + skipped);
            pick.1
        }
    };
    let confirm = measure(rounded, BALANCE_SEED0 + CONFIRM_OFFSET, plan.confirm_seeds)?;
    Ok(BalanceResult {
        handicap: rounded,
        in_band: in_band_for(&confirm, target),
        confirm,
        steps,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn figures(win_share: f64, ko_median: f64) -> Stats {
        Stats {
            n: 3_000,
            decided: 2_900,
            win_share,
            ko_median,
            // far from every band: a band that read the mean instead of the median would say so
            ko_mean: 75.0,
            ko_p10: 40.0,
            ko_p90: 58.0,
            no_ko_share: 0.03,
            lead_changes_mean: 0.6,
            fit_rate: 0.01,
            ko_hist: [0; crate::stats::KO_BINS],
        }
    }

    #[test]
    fn the_band_is_40_to_60_percent_and_49_to_52_s() {
        assert!(in_band(&figures(0.5, 50.5)));
        assert!(
            in_band(&figures(0.40, 49.0)) && in_band(&figures(0.60, 52.0)),
            "the ends are in"
        );
        assert!(!in_band(&figures(0.399, 50.5)) && !in_band(&figures(0.601, 50.5)));
        assert!(!in_band(&figures(0.5, 48.99)) && !in_band(&figures(0.5, 52.01)));
        assert!(!in_band(&figures(f64::NAN, 50.5)));
    }

    /// Boxing's target is the kit's aim, written out: half the wins, a median K.O. at 50.5 s, in the band at 40 to 60 %
    /// and 49 to 52 s, a fight with no K.O. at the stats' own time; four rounds, A B A B, and the middle of the last
    /// bracket for the answer, as boxing's balance always ran.
    #[test]
    fn boxing_target_unchanged() {
        let today = BalanceTarget {
            win_share: 0.5,
            ko: 50.5,
            ko_by: KoBy::Median,
            band_win: (0.40, 0.60),
            band_ko: (49.0, 52.0),
            no_ko: None,
            rounds: 4,
            pick: Pick::Midpoint,
        };
        assert_eq!(BalanceTarget::BOXING, today);
    }

    /// A target with its own time for a fight with no K.O. counts each such fight there in the mean, as if the stats
    /// had summed it there; without one, and in the median, the stats' own figure is read.
    #[test]
    fn a_target_counts_a_fight_with_no_ko_at_its_own_time() {
        use crate::stats::Outcome;
        let row = |winner, t_ko| Outcome {
            winner,
            t_ko,
            lead_changes: 0,
            fits: false,
        };
        // the stats' times are [50, 52, 99, 99]: mean 75, median 75.5; at 61 s the mean is (50 + 52 + 61 + 61) / 4
        let stats = Stats::of(&[
            row(Some(0), Some(50.0)),
            row(None, None),
            row(Some(1), Some(52.0)),
            row(None, None),
        ])
        .unwrap();
        assert_eq!((stats.ko_mean, stats.ko_median, stats.no_ko_share), (75.0, 75.5, 0.5));
        let by_mean = BalanceTarget {
            ko: 56.0,
            ko_by: KoBy::Mean,
            band_ko: (55.0, 57.0),
            ..BalanceTarget::BOXING
        };
        let at_61 = BalanceTarget {
            no_ko: Some(61.0),
            ..by_mean
        };
        assert_eq!(by_mean.ko_of(&stats), 75.0);
        assert_eq!(at_61.ko_of(&stats), 56.0);
        assert!(in_band_for(&stats, &at_61) && !in_band_for(&stats, &by_mean));
        // the median is the stats' own, whatever the target's time
        let median_61 = BalanceTarget {
            no_ko: Some(61.0),
            ..BalanceTarget::BOXING
        };
        assert_eq!(
            (BalanceTarget::BOXING.ko_of(&stats), median_61.ko_of(&stats)),
            (75.5, 75.5)
        );
        // with no fight out of time the time changes nothing; on uneven times the figure is the mean of the times with
        // the fights out of time at 61 s, to the last bits but a few
        let times = [41.94, 53.47, 54.35, 55.47, 40.66, 57.02];
        let mut rows: Vec<Outcome> = times.iter().map(|&t| row(Some(0), Some(t))).collect();
        let all_decided = Stats::of(&rows).unwrap();
        assert_eq!(at_61.ko_of(&all_decided), all_decided.ko_mean);
        rows.extend([row(None, None), row(None, None)]);
        let direct = (times.iter().sum::<f64>() + 2.0 * 61.0) / 8.0;
        let read = at_61.ko_of(&Stats::of(&rows).unwrap());
        assert!((read - direct).abs() < 1e-12, "{read} against {direct}");
    }

    #[test]
    fn the_band_reads_the_ko_figure_the_target_aims() {
        let mean = BalanceTarget {
            ko: 51.0,
            ko_by: KoBy::Mean,
            band_ko: (49.0, 53.0),
            ..BalanceTarget::BOXING
        };
        let with_mean = |win_share, ko_median, ko_mean| Stats {
            ko_mean,
            ..figures(win_share, ko_median)
        };
        // boxing reads the median, a target by the mean reads the mean
        assert!(in_band_for(&with_mean(0.5, 50.5, 75.0), &BalanceTarget::BOXING));
        assert!(!in_band_for(&with_mean(0.5, 50.5, 75.0), &mean));
        assert!(in_band_for(&with_mean(0.5, 99.0, 51.0), &mean));
        assert!(!in_band_for(&with_mean(0.5, 99.0, 51.0), &BalanceTarget::BOXING));
        // the target's own ends, both in; the win share is read as for boxing
        assert!(in_band_for(&with_mean(0.40, 99.0, 49.0), &mean) && in_band_for(&with_mean(0.60, 99.0, 53.0), &mean));
        assert!(!in_band_for(&with_mean(0.5, 99.0, 48.99), &mean) && !in_band_for(&with_mean(0.5, 99.0, 53.01), &mean));
        assert!(
            !in_band_for(&with_mean(0.399, 99.0, 51.0), &mean) && !in_band_for(&with_mean(0.601, 99.0, 51.0), &mean)
        );
        assert!(!in_band_for(&with_mean(0.5, 99.0, f64::NAN), &mean));
        // `in_band` is boxing's band
        for w in [0.3, 0.4, 0.5, 0.6, 0.61, f64::NAN] {
            for k in [48.0, 49.0, 50.5, 52.0, 52.5, 99.0, f64::NAN] {
                let s = with_mean(w, k, 101.0 - k);
                assert_eq!(in_band(&s), in_band_for(&s, &BalanceTarget::BOXING), "{w} {k}");
            }
        }
    }

    #[test]
    fn a_handicap_is_its_scale_times_and_over_the_root_of_its_ratio() {
        // the kit's hand-tuned 2.0 / 0.40: ratio 5, scale sqrt(0.8)
        let h = handicap(dmath::ln(5.0), dmath::ln(0.8_f64.sqrt()));
        assert!((h[0] - 2.0).abs() < 1e-12 && (h[1] - 0.4).abs() < 1e-12, "{h:?}");
        assert_eq!(handicap(0.0, 0.0), [1.0, 1.0]);
        // the ends of the two intervals: no handicap below 0.08 or above 11.4 is ever tried
        let low = handicap(dmath::ln(1.0 / RATIO_SPAN), dmath::ln(1.0 / SCALE_SPAN));
        assert!((low[0] - 0.25 / 8.0_f64.sqrt()).abs() < 1e-12 && (low[1] - 0.25 * 8.0_f64.sqrt()).abs() < 1e-12);
    }
}
