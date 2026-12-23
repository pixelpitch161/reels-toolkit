//! Story analysis of a recording, the beat-sheet fit and score, seed search, balance and shortlist filters.
//!
//! [`story`] reads one recorded fight the way `projects/ballfight/kit/story.py` `story()` does (who led, the lead
//! changes, the captions, the desperation moves, the longest stretch without a hit); [`score`] is that file's
//! `score()`: the beat sheet's hard windows and the soft story score the seed search ranks fights by.
//!
//! [`search`] fights seeds upward and keeps a ranked shortlist (`kit/search.py`); [`Filters`] narrow it;
//! [`stats`] pools many fights into the figures `kit/tuning.py` prints, and [`auto_balance`] finds the handicap
//! that makes a pairing even. All three give the same answer for any number of worker threads. Each has a form that
//! takes a game's own fight as a closure, [`search_by`], [`stats_by`] and [`auto_balance_by`] (with the game's
//! [`BalanceTarget`]), so every game the Studio plays is searched, counted and balanced the same way; the forms
//! without are boxing's.
//!
//! [`bar`] is Bar Fight's: a match's story and verdict ([`bar_story`], [`bar::judge`]), its fight of a seed for those
//! forms ([`fight_bar`]) and its balance target ([`bar_balance_target`]).
//! [`dive`] is Stage Dive's: the story and verdict of a recorded match ([`judge_dive`], [`fight_dive`] for the
//! search) and each side's win shares for Balance ([`dive_shares`]). [`stage_dive`] is the same by the full health
//! rules, which take its place.

pub mod balance;
pub mod bar;
pub mod dive;
pub mod filters;
pub mod score;
pub mod search;
pub mod stage_dive;
pub mod stats;
pub mod story;

pub use balance::{
    BALANCE_SEED0, BalancePlan, BalanceProgress, BalanceResult, BalanceRound, BalanceStep, BalanceTarget, KoBy, Pick,
    auto_balance, auto_balance_by, auto_balance_with, in_band, in_band_for,
};
pub use bar::{BarSheet, TurnMark, bar_balance_target, bar_story, fight_bar};
pub use dive::{
    Balanced, DICE_REROLL, DiveFacts, DiveSheet, FAIR, Shares, balance_dive, balance_squads, balance_squads_from,
    dive_facts, dive_shares, dive_story, fair_shares, fight_dive, judge_dive,
};
pub use filters::Filters;
pub use score::{BeatSheet, Verdict, score};
pub use search::{
    Candidate, Halt, KEEP_MISFITS, SearchEnd, SearchOpts, SearchProgress, SearchResult, fight, rank, search, search_by,
    shortlist,
};
pub use stats::{KO_BINS, KO_HIST_FROM, Outcome, Stats, ko_hist, stats, stats_by, stats_until};
pub use story::{Story, story, story_at};
