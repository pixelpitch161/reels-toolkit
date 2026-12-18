//! What a balance run or a measurement found.

use serde::{Deserialize, Serialize};

use crate::model::draft::DiveDraft;

/// The numbers of a set of fights on seeds the search never uses. Kept in the request health book
/// (`config/health.toml`), so it reads and writes as TOML.
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct BalanceStats {
    pub fights: u32,
    /// The left fighter's share of decided fights.
    pub win_share: f64,
    /// K.O. times in seconds: the median and the 10th and 90th percentiles.
    pub ko_median: f64,
    pub ko_p10: f64,
    pub ko_p90: f64,
    /// The share of fights with no K.O.
    pub no_ko_share: f64,
    pub lead_changes_mean: f64,
    /// The share of fights that fit the beat sheet.
    pub fit_rate: f64,
    /// K.O. counts in 28 one-second bins, 30 s to 58 s.
    pub ko_hist: Vec<u32>,
    /// How long the run took.
    pub seconds: f64,
}

impl BalanceStats {
    /// The win split is fair enough: the left fighter wins between 40 and 60 percent of decided fights.
    pub fn in_range(&self) -> bool {
        (0.40..=0.60).contains(&self.win_share)
    }
}

/// How far a share may be past a band's edge and still count as in it (`bf_story`'s own slack: a share is a ratio of
/// counts, and `0.25 - 0.18` is a hair over `0.07` in floating point).
const BAND_SLACK: f64 = 1e-9;

/// Whether a Stage Dive's shares are fair, as `bf_story::dive_shares` judges them (design 8.4): two sides each win 40
/// to 60 percent; three or more (a Free For All, fighter by fighter) each win within 7 points of an even share.
/// Never fair when no test match ended in a K.O. (every share 0). The setup sheet's fairness line and the desk's
/// Balance row both judge with this, so they agree.
pub fn dive_fair(shares: &[f64]) -> bool {
    if shares.is_empty() || shares.iter().sum::<f64>() <= 0.0 {
        return false;
    }
    if shares.len() == 2 {
        shares
            .iter()
            .all(|s| (0.40 - BAND_SLACK..=0.60 + BAND_SLACK).contains(s))
    } else {
        let even = 1.0 / shares.len() as f64;
        shares.iter().all(|&s| (s - even).abs() <= 0.07 + BAND_SLACK)
    }
}

/// What a Stage Dive's Balance found (design 8.4, Task 21b): the test matches of the match as set, and for an unfair
/// squad Balance's one step (BL2) and its second test.
#[derive(Clone, Debug, PartialEq)]
pub struct DiveBalance {
    /// Each side's share of the decided test matches, in side order (a Free For All's fighter by fighter): of the
    /// match the step made when Balance took one, else of the match as set.
    pub shares: Vec<f64>,
    /// The share of those test matches with no K.O.
    pub no_ko: f64,
    /// How many test matches a test played.
    pub fights: u32,
    /// Fair as Stage Dive ([`dive_fair`]): Find fights may run.
    pub fair: bool,
    /// Balance's one step, when it made the match fair: the draft's Stage Dive with the weaker squad one more (or the
    /// stronger one fewer), the stage and the start squares following.
    pub step: Option<DiveDraft>,
    /// Why the match can't be made as Stage Dive, as a clause ("the one on one isn't fair, so the request waits for
    /// boxing or Bar Fight"); `None` when it is fair.
    pub why: Option<String>,
    /// How long it took, in seconds.
    pub seconds: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(win_share: f64) -> BalanceStats {
        BalanceStats {
            fights: 3_000,
            win_share,
            ko_median: 50.6,
            ko_p10: 44.2,
            ko_p90: 56.9,
            no_ko_share: 0.0,
            lead_changes_mean: 2.6,
            fit_rate: 0.08,
            ko_hist: vec![0; 28],
            seconds: 1.4,
        }
    }

    /// Stage Dive's fairness is `bf_story`'s: 40 to 60 percent for two sides, within 7 points of an even share for
    /// more, never with no K.O.; a share a hair over the edge (from floating point) still counts.
    #[test]
    fn dive_fairness_is_the_engines() {
        assert!(dive_fair(&[0.40, 0.60]));
        assert!(dive_fair(&[0.5, 0.5]));
        assert!(!dive_fair(&[0.396, 0.604]), "rounds to 40 %, but is under it");
        assert!(!dive_fair(&[0.0, 0.0]));
        assert!(!dive_fair(&[]));
        assert!(dive_fair(&[0.18, 0.32, 0.25, 0.25]));
        assert!(dive_fair(&[0.25 - 0.07, 0.25, 0.25, 0.25 + 0.07]));
        assert!(!dive_fair(&[0.17, 0.33, 0.25, 0.25]));
        assert!(!dive_fair(&[0.30, 0.27, 0.43]));
    }

    #[test]
    fn the_win_range_is_40_to_60() {
        assert!(stats(0.40).in_range());
        assert!(stats(0.60).in_range());
        assert!(stats(0.47).in_range());
        assert!(!stats(0.39).in_range());
        assert!(!stats(0.61).in_range());
    }
}
