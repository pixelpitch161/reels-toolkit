//! What a balance run or a measurement found.

use serde::{Deserialize, Serialize};

use crate::model::stages::StageChoice;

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

/// What a Stage Dive's Balance found: the two dials of its match, and how its fights go with them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DiveBalance {
    /// How hard everybody hits, so that the fight ends on time; 0 when the match can't be fought on its stage.
    pub pace: f64,
    /// How hard each side hits, so that the stage doesn't decide the fight.
    pub home: Vec<f64>,
    /// Each side's share of the fights somebody won, in side order (a Free For All's fighter by fighter).
    pub shares: Vec<f64>,
    /// How many fights said so.
    pub fights: u32,
    /// The share of them whose last knock-out came when the video needs it, and of those Find fights would keep.
    pub on_time: f64,
    pub fits: f64,
    /// What is wrong with the match on this stage, as a sentence; `None` when Find fights may run.
    pub trouble: Option<String>,
    /// A ready stage where the same match works, when something is wrong.
    pub offer: Option<StageChoice>,
    /// How long it took, in seconds.
    pub seconds: f64,
}

impl DiveBalance {
    /// The balance of a match that can't be fought on its stage, and `why`.
    pub fn refused(why: String) -> DiveBalance {
        DiveBalance {
            trouble: Some(why),
            ..DiveBalance::default()
        }
    }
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

    #[test]
    fn the_win_range_is_40_to_60() {
        assert!(stats(0.40).in_range());
        assert!(stats(0.60).in_range());
        assert!(stats(0.47).in_range());
        assert!(!stats(0.39).in_range());
        assert!(!stats(0.61).in_range());
    }
}
