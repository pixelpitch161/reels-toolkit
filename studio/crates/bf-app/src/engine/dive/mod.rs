//! Stage Dive's side of the desk's engine work (Task 21b; design 8.4): Balance, Find fights, the autopilot's
//! finder and request health for a Stage Dive draft. Each existing handler hands a Stage Dive's work here with a
//! short dispatch at its top; boxing's and Bar Fight's work is theirs, unchanged.
//!
//! - [`balance`]: Balance of the match as set: [`balance::TESTS`] test matches (`bf_story::dive_shares`, the
//!   fairness line's seeds and count, so the desk and the setup sheet agree), and for an unfair squad BL2's one step
//!   and a second test. `AutoBalance` may take the step, `Measure` tests the match as it stands; both answer
//!   `Event::DiveBalanced`.
//! - [`search`]: the fight of a seed for the desk's search and the finder (`bf_story::fight_dive` against
//!   `DiveSheet`), keyed by the fight file's search key, which holds the game and the match.
//! - [`health`]: a Stage Dive request's health: Balance's test of its match (`Event::DiveHealth` when fair, else
//!   `Event::HealthFailed`).
//! - [`finder`]: the autopilot's balance step for a Stage Dive draft: the same test, with no step.
//! - [`frames`]: a Stage Dive's card frames and previews, stills of its own picture (Task 21c).
//! - [`take`]: a Stage Dive take's match, story, frames and sound (Task 21c).
//! - [`job`]: the match a Stage Dive job renders, through `bf_export::run_dive_job` (Task 21c).

pub mod balance;
pub mod finder;
pub mod frames;
pub mod health;
pub mod job;
pub mod search;
pub mod take;

/// Stage Dive's squads sample (`fights/dive/flutes_vs_euphoniums.toml`, seed 39, a K.O. in the window) as a draft.
#[cfg(test)]
pub(crate) fn squads_sample() -> crate::model::draft::Draft {
    const SQUADS: &str = include_str!("../../../../../fights/dive/flutes_vs_euphoniums.toml");
    let ff = bf_core::fightfile::FightFile::parse(SQUADS).expect("the sample");
    crate::engine::convert::draft_of(&ff, SQUADS)
}
