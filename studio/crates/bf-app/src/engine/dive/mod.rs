//! Stage Dive's side of the desk's engine work. Each handler hands a Stage Dive's work here with a short dispatch at its
//! top; boxing's and Bar Fight's work is theirs.
//!
//! - [`balance`]: the two dials of a match on its stage (`bf_dive::dial`), how its fights go with them, and what is wrong
//!   when they can't make it fair or end on time, with a stage where it works; the answer to `AutoBalance` and
//!   `Measure`, and what a request's health check and the autopilot's finder go by.
//! - [`search`]: the fight of a seed for the desk's search and the finder (`bf_story::stage_dive`), and what a card and
//!   the timeline tell of it besides.
//! - [`health`]: a Stage Dive request's or an autopilot row's health.
//! - [`finder`]: the autopilot's dials for a match, on another stage where the one it has doesn't work.
//! - [`frames`]: a Stage Dive's card frames and previews.
//! - [`take`]: a Stage Dive take's fight, story, frames and sound.
//! - [`job`]: the fight a Stage Dive's video is made of.
//! - [`stand_in`]: what the picture, the sound and the video take until theirs know the new fights.

pub mod balance;
pub mod finder;
pub mod frames;
pub mod health;
pub mod job;
pub mod search;
pub mod stand_in;
pub mod take;

use bf_core::fightfile::FightFile;
use bf_dive::play::run;
use bf_dive::record::Match;
use bf_dive::setup::Setup;

use crate::engine::convert;
use crate::model::draft::Draft;
use crate::wording;

/// The set-up of the draft's Stage Dive, its dials as the draft has them; or why there is none, in words.
pub(crate) fn setup_of(draft: &Draft) -> Result<Setup, String> {
    let ff = convert::fight_file(draft)?;
    Setup::from_fight_file(&ff, 0).map_err(|e| wording::sentence(&e.0))
}

/// The fight of `seed` that the Stage Dive file `ff` holds; or why there is none, in words.
pub(crate) fn fight_of(ff: &FightFile, seed: u64) -> Result<Match, String> {
    let setup = Setup::from_fight_file(ff, seed).map_err(|e| wording::sentence(&e.0))?;
    Ok(run(&setup))
}

/// Stage Dive's sample of three FLUTES against three EUPHONIUMS (`fights/dive/flutes_vs_euphoniums.toml`) as a draft.
#[cfg(test)]
pub(crate) fn teams_sample() -> Draft {
    const TEAMS: &str = include_str!("../../../../../fights/dive/flutes_vs_euphoniums.toml");
    let ff = FightFile::parse(TEAMS).expect("the sample");
    convert::draft_of(&ff, TEAMS)
}

/// [`teams_sample`] with a seed that is won.
#[cfg(test)]
pub(crate) fn won_sample() -> Draft {
    let mut draft = teams_sample();
    draft.seed = (1..200).find(|&seed| {
        let ff = convert::fight_file(&draft).expect("a fight file");
        fight_of(&ff, seed).is_ok_and(|m| m.t_ko().is_some())
    });
    assert!(draft.seed.is_some(), "no seed is won");
    draft
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use bf_core::fightfile::Game;
    use bf_dive::kit::no_moves;
    use bf_dive::lineup::Kind;

    use super::*;
    use crate::engine::content;
    use crate::model::queue::JobUpdate;
    use crate::model::shortlist::FilterSpec;
    use crate::seam::Event;

    /// A fighter joins Boxing first and has no Stage Dive moves until they are asked for (Aedan, 2026-12-22). A Stage
    /// Dive draft with one, as one of the pair or on another spot, is answered in the Desk's one sentence (or with
    /// nothing to show) by every part of the engine that plays its fight, and never panics.
    #[test]
    fn a_fighter_without_moves_is_said_in_words() {
        let without: Vec<String> = (content::roster().left_out(Game::StageDive).into_iter())
            .map(|f| f.name.clone())
            .collect();
        assert!(!without.is_empty());
        for name in &without {
            let dive = |kind: Kind| -> Draft {
                let mut d = crate::engine::tests::starting_draft();
                d.game = Game::StageDive;
                d.dive.kind = kind;
                d.dive.others = ["OBOE", "TUBA"].map(String::from).to_vec();
                d.dive.settle(1);
                d
            };
            let mut drafts = Vec::new();
            for corner in 0..2 {
                for kind in Kind::ALL {
                    let mut d = dive(kind);
                    d.fighters[corner] = name.clone();
                    drafts.push(d);
                }
            }
            for (kind, spot) in [(Kind::Teams, 1), (Kind::FreeForAll, 3)] {
                let mut d = dive(kind);
                assert!(d.dive.put(&mut d.fighters, spot, name));
                drafts.push(d);
            }
            for d in &drafts {
                refused_in_words(d, name);
            }
        }
    }

    /// The fight file of `d` as a copy of the app would write it in which `name` has moves: that of the same draft with
    /// a fighter that has them, under the other name.
    fn file_of(d: &Draft, name: &str) -> FightFile {
        const STAND_IN: &str = "HARP";
        let mut d = d.clone();
        let mates = d.dive.mates.iter_mut().flatten();
        let everyone = d.fighters.iter_mut().chain(mates).chain(&mut d.dive.others);
        for fighter in everyone.filter(|f| *f == name) {
            *fighter = STAND_IN.to_string();
        }
        let toml = (convert::fight_file(&d).expect("a fight file").to_toml())
            .replace(&format!("\"{STAND_IN}\""), &format!("\"{name}\""))
            .replace(&format!("\n{STAND_IN} ="), &format!("\n\"{name}\" ="));
        FightFile::parse(&toml).expect("still a fight file")
    }

    /// Every part of the engine that plays the fight of `d` says that `name` has no moves, or shows nothing.
    #[track_caller]
    fn refused_in_words(d: &Draft, name: &str) {
        let cancel = AtomicBool::new(false);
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
        says(&balance::judge(d, balance::Ask::Dial, &|| false).expect_err("a balance"));
        assert!(frames::fought(d, 1).is_none());
        assert!(frames::previews(d, 1..=3, &|| false).is_empty());
        match health::check(d.fighters.clone(), d, &cancel) {
            Event::HealthFailed { text, .. } => says(&text),
            other => panic!("{name}: {other:?}"),
        }
        says(&convert::fight_file(d).expect_err("a fight file"));
        // a file that names it all the same (a queue of another day): said, and nothing panics
        let ff = file_of(d, name);
        assert_eq!(convert::no_moves_in(&ff), Some(sentence));
        let says = |said: &str| assert!(said.contains(&no_moves(name)), "{said}");
        says(&take::fight(&ff, 1).expect_err("a take"));
        match job::fight(&ff, 1) {
            Err(JobUpdate::Failed { detail, .. }) => says(&detail),
            other => panic!("{name}: {:?}", other.err()),
        }
    }
}
