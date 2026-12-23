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

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use bf_core::fightfile::{FightFile, Game};
    use bf_stagedive::kit::no_moves;
    use bf_story::Halt;

    use crate::engine::fill::{Tests, places_for, test_match};
    use crate::engine::{content, convert};
    use crate::model::draft::{Draft, Fill, Kind, Place, Start};
    use crate::model::queue::JobUpdate;
    use crate::model::shortlist::FilterSpec;
    use crate::seam::Event;
    use crate::wording;

    /// A fighter joins Boxing first and has no Stage Dive moves until they are asked for (Aedan, 2026-12-22). A Stage
    /// Dive draft with one, as a lead or in a place, is answered in the Desk's one sentence (or with nothing to show) by
    /// every part of the engine that plays its match, and never panics.
    #[test]
    fn a_fighter_without_moves_is_said_in_words() {
        let place = |name: &str| Place {
            name: Some(name.to_string()),
            locked: true,
        };
        let without: Vec<String> = (content::roster().left_out(Game::StageDive).into_iter())
            .map(|f| f.name.clone())
            .collect();
        for name in &without {
            let dive = |kind: Kind| -> Draft {
                let mut d = crate::engine::tests::starting_draft();
                d.game = Game::StageDive;
                d.dive.kind = kind;
                d
            };
            let mut drafts = Vec::new();
            for corner in 0..2 {
                for kind in [Kind::Duel, Kind::Squads] {
                    let mut d = dive(kind);
                    d.fighters[corner] = name.clone();
                    drafts.push(d);
                }
            }
            let mut pairs = dive(Kind::Pairs);
            pairs.dive.places = vec![place(name), place("TUBA")];
            let mut all = dive(Kind::FreeForAll);
            all.dive.start = Start::Ring;
            all.dive.players = 4;
            all.dive.places = vec![place("OBOE"), place(name)];
            drafts.extend([pairs, all]);
            for d in &drafts {
                refused_in_words(d, name);
            }

            // a lead without moves whose partners an auto fill looks for
            let cancel = AtomicBool::new(false);
            let few = Tests {
                count: 2,
                workers: 2,
                cancel: &cancel,
            };
            let mut open = dive(Kind::Pairs);
            open.fighters[0] = name.clone();
            for fill in [Fill::Fairest, Fill::SameFamily] {
                open.dive.fill = fill;
                let Err(Halt::Failed(said)) = places_for(&open, &few) else {
                    panic!("{name}: places were filled");
                };
                assert_eq!(said, wording::no_moves(Game::StageDive, name));
            }
        }
    }

    /// The fight file of `d` as a copy of the app would write it in which `name` has moves: that of the same draft with
    /// a fighter that has them, under the other name.
    fn file_of(d: &Draft, name: &str) -> FightFile {
        const STAND_IN: &str = "HARP";
        let mut d = d.clone();
        let places = d.dive.places.iter_mut().filter_map(|p| p.name.as_mut());
        for fighter in d.fighters.iter_mut().chain(places).filter(|f| *f == name) {
            *fighter = STAND_IN.to_string();
        }
        let toml = (convert::fight_file(&d).expect("a fight file").to_toml())
            .replace(&format!("\"{STAND_IN}\""), &format!("\"{name}\""))
            .replace(&format!("\n{STAND_IN} ="), &format!("\n\"{name}\" ="));
        FightFile::parse(&toml).expect("still a fight file")
    }

    /// Every part of the engine that plays the match of `d` says that `name` has no moves, or shows nothing.
    #[track_caller]
    fn refused_in_words(d: &Draft, name: &str) {
        let cancel = AtomicBool::new(false);
        let few = Tests {
            count: 2,
            workers: 2,
            cancel: &cancel,
        };
        let sentence = wording::no_moves(Game::StageDive, name);
        let says = |said: &str| assert_eq!(said, sentence);
        match content::describe(1, d) {
            Event::FightInfo {
                problem: Some(said),
                title_card: None,
                ..
            } => says(&said),
            other => panic!("{name}: {other:?}"),
        }
        match crate::engine::search::seeded(d, &FilterSpec::default()) {
            Err(said) => says(&said),
            Ok(_) => panic!("{name} can be searched"),
        }
        for halt in [super::balance::judge(d, &few, true).err(), test_match(d, &few).err()] {
            match halt {
                Some(Halt::Failed(said)) => says(&said),
                other => panic!("{name}: {other:?}"),
            }
        }
        assert!(super::frames::fought(d, 1).is_none());
        assert!(super::frames::previews(d, 1..=3, &|| false).is_empty());
        match super::health::check(d.fighters.clone(), d, 2, &cancel) {
            Event::HealthFailed { text, .. } => says(&text),
            other => panic!("{name}: {other:?}"),
        }
        says(&convert::fight_file(d).expect_err("a fight file"));
        // a file that names it all the same (a queue of another day): said, and nothing panics
        let ff = file_of(d, name);
        assert_eq!(convert::no_moves_in(&ff), Some(sentence));
        let says = |said: &str| assert!(said.contains(&no_moves(name)), "{said}");
        says(&super::take::fight(&ff, 1).expect_err("a take"));
        match super::job::fight(&ff, 1) {
            Err(JobUpdate::Failed { detail, .. }) => says(&detail),
            other => panic!("{name}: {:?}", other.err()),
        }
    }
}
