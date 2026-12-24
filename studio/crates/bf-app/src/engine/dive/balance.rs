//! A Stage Dive's Balance: the two dials that make its fights end when the video needs it and keep the stage from
//! deciding them ([`bf_dive::dial`]), found with a few hundred test fights of exactly this match on exactly this stage,
//! in about a second on one thread.
//!
//! What the dials can't do is said in a sentence ([`DiveBalance::trouble`]), with a stage where the same match works
//! ([`DiveBalance::offer`]).

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use bf_core::fightfile::{Game, PLAIN_STAGE};
use bf_dive::dial::{Dials, Trouble, dial, form, trouble};
use bf_dive::setup::Setup;

use crate::engine::{Ctx, convert};
use crate::model::Gen;
use crate::model::balance::DiveBalance;
use crate::model::draft::{DiveDraft, Draft};
use crate::model::stages::{StageChoice, shapes_for};
use crate::seam::Event;
use crate::wording;

/// How many fights say how a match goes with the dials it has.
pub const FIGHTS: u32 = 100;
/// How many other stages an unfit match is tried on at most.
const OFFERS: usize = 4;

/// What is asked of a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Its dials, found anew.
    Dial,
    /// How its fights go with the dials it has (an opened fight file's); found when it has none.
    Keep,
}

/// `AutoBalance` or `Measure` of a Stage Dive draft: `Event::DiveBalanced`, or `Event::BalanceFailed` in words when the
/// match can't be fought. A stopped run sends nothing.
pub fn run(ctx: &Ctx, r#gen: Gen, draft: &Draft, cancel: &AtomicBool, ask: Ask) {
    let stop = || cancel.load(Ordering::SeqCst);
    let event = match judge(draft, ask, &stop) {
        Ok(balance) => Event::DiveBalanced { r#gen, balance },
        Err(text) => Event::BalanceFailed { r#gen, text },
    };
    if !stop() {
        ctx.emit(event);
    }
}

/// Balance of the draft's Stage Dive (see the module's notes), cut short when `stop` says so (the answer is worth nothing
/// then); or why it can't be fought, in words.
pub fn judge(draft: &Draft, ask: Ask, stop: &dyn Fn() -> bool) -> Result<DiveBalance, String> {
    let t0 = Instant::now();
    if draft.game != Game::StageDive {
        return Err("Only a Stage Dive has dials.".to_string());
    }
    let mut balance = match why_not(draft) {
        // it can't be fought here, so only another stage is left to say
        Some(why) => DiveBalance::refused(why),
        None => {
            let setup = super::setup_of(draft)?;
            let dials = match ask {
                Ask::Keep if draft.dive.pace > 0.0 => Dials {
                    pace: setup.pace,
                    home: setup.home.clone(),
                    form: form(&setup.with_seed(1), FIGHTS),
                },
                _ => dial(&setup, stop),
            };
            of_dials(draft, &setup, dials)
        }
    };
    if balance.trouble.is_some() && !stop() {
        balance.offer = offer(draft, stop);
    }
    balance.seconds = t0.elapsed().as_secs_f64();
    Ok(balance)
}

/// Why the draft's match can't be fought on its stage, when another stage would do; anything else that is wrong with it is
/// the fight file's to say.
fn why_not(draft: &Draft) -> Option<String> {
    let mut plain = draft.clone();
    plain.dive.stage = StageChoice::Plain;
    plain.dive.settle(0);
    let elsewhere = plain.dive.trouble(&plain.fighters).is_none() && convert::fight_file(&plain).is_ok();
    draft.dive.trouble(&draft.fighters).filter(|_| elsewhere)
}

/// What the desk says of the draft's match with these dials.
fn of_dials(draft: &Draft, setup: &Setup, dials: Dials) -> DiveBalance {
    let words = trouble(&dials).map(|t| match t {
        Trouble::Unfair { side } => {
            let side = usize::from(side);
            let names: Vec<&str> = setup.sides.get(side).into_iter().flatten().map(|kit| kit.key).collect();
            let wins = dials.form.wins.get(side).copied().unwrap_or(0.0);
            format!(
                "Not fair here: {} would win {} of 100.",
                wording::side_name(&names),
                (100.0 * wins).round() as u32
            )
        }
        Trouble::TooSlow => format!(
            "This stage is too slow for {}: hardly any ends in time.",
            draft.dive.fight_words()
        ),
        Trouble::TooFast => format!(
            "This stage is too tight for {}: it is over too soon.",
            draft.dive.fight_words()
        ),
    });
    DiveBalance {
        pace: dials.pace,
        home: dials.home,
        shares: dials.form.wins,
        fights: dials.form.fights,
        on_time: dials.form.on_time,
        fits: dials.form.fits,
        trouble: words,
        offer: None,
        seconds: 0.0,
    }
}

/// The draft's match on another stage, its start settled there.
pub(crate) fn moved_to(draft: &Draft, stage: &StageChoice) -> Draft {
    let mut there = draft.clone();
    there.dive.stage = stage.clone();
    there.dive.settle(draft.music_seed);
    there
}

/// A ready stage where the draft's match is fair and on time: the plain square before the others. None when a few of them
/// don't do either, or `stop` says so.
fn offer(draft: &Draft, stop: &dyn Fn() -> bool) -> Option<StageChoice> {
    let shapes = shapes_for(draft.dive.heads());
    (std::iter::once(PLAIN_STAGE).chain(shapes))
        .map(StageChoice::of_key)
        .filter(|stage| *stage != draft.dive.stage)
        .take(OFFERS)
        .take_while(|_| !stop())
        .find(|stage| {
            let there = moved_to(draft, stage);
            super::setup_of(&there).is_ok_and(|setup| trouble(&dial(&setup, stop)).is_none())
        })
        .filter(|_| !stop())
}

/// The draft's match with what Balance found: its dials.
pub(crate) fn with_dials(dive: &DiveDraft, balance: &DiveBalance) -> DiveDraft {
    DiveDraft {
        pace: balance.pace,
        home: balance.home.clone(),
        ..dive.clone()
    }
}

#[cfg(test)]
mod tests {
    use bf_dive::lineup::Kind;

    use super::*;
    use crate::engine::dive::teams_sample;
    use crate::engine::{test_engine, wait_for};
    use crate::model::stages::OwnStage;
    use crate::seam::Command;

    /// Balance finds dials with which the sample's fights are fair and on time; the same dials kept say the same about
    /// as well, and the engine answers `AutoBalance` and `Measure` with them.
    #[test]
    fn the_dials_make_the_sample_fair_and_on_time() {
        let mut draft = teams_sample();
        let b = judge(&draft, Ask::Dial, &|| false).expect("dials");
        assert_eq!((b.trouble.as_deref(), &b.offer), (None, &None), "{b:?}");
        assert!(b.pace > 0.0 && b.home.len() == 2 && b.shares.len() == 2, "{b:?}");
        assert!(
            b.on_time > 0.2 && b.shares.iter().all(|s| (0.3..=0.7).contains(s)),
            "{b:?}"
        );

        draft.dive = with_dials(&draft.dive, &b);
        let kept = judge(&draft, Ask::Keep, &|| false).expect("measured");
        assert_eq!((kept.pace, &kept.home), (b.pace, &b.home));
        assert!((kept.on_time - b.on_time).abs() < 0.25, "{kept:?} beside {b:?}");

        let (engine, root) = test_engine();
        for (generation, ask) in [
            (
                3,
                Command::AutoBalance {
                    r#gen: 3,
                    draft: draft.clone(),
                },
            ),
            (
                4,
                Command::Measure {
                    r#gen: 4,
                    draft: draft.clone(),
                },
            ),
        ] {
            engine.send(ask);
            let answer = wait_for(&engine, 60.0, |e| {
                matches!(e, Event::DiveBalanced { .. } | Event::BalanceFailed { .. })
            });
            let Event::DiveBalanced { r#gen, balance } = answer else {
                panic!("{answer:?}");
            };
            assert_eq!((r#gen, balance.trouble), (generation, None));
        }
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }

    /// A match its stage has no room for is said in one line, with a stage where it works.
    #[test]
    fn a_stage_that_does_not_do_offers_another() {
        let mut draft = teams_sample();
        draft.dive.a_side = 4;
        draft.dive.stage = StageChoice::of_key("club");
        draft.dive.settle(1);
        let b = judge(&draft, Ask::Dial, &|| false).expect("an answer");
        assert_eq!(b.trouble.as_deref(), Some("This stage is too small for a 4 v 4."));
        let there = moved_to(&draft, b.offer.as_ref().expect("another stage"));
        assert_eq!(there.dive.trouble(&there.fighters), None);
        assert_eq!(judge(&there, Ask::Dial, &|| false).expect("dials").trouble, None);
        // one of the user's own in pieces, the same
        draft.dive.stage = StageChoice::Own(OwnStage {
            name: "Apart".to_string(),
            rows: ["######", "######", "......", "######", "######"]
                .map(String::from)
                .to_vec(),
        });
        let b = judge(&draft, Ask::Dial, &|| false).expect("an answer");
        assert!(b.trouble.is_some_and(|t| t.contains("reach everyone")), "said in words");
        assert!(b.offer.is_some());
    }

    /// Every kind of fight at its largest gets an answer that makes sense.
    #[test]
    fn the_largest_fights_are_dialled() {
        for (kind, stage) in [(Kind::Teams, "field"), (Kind::FreeForAll, "corners")] {
            let mut draft = teams_sample();
            draft.dive.kind = kind;
            (draft.dive.a_side, draft.dive.players) = (4, 6);
            draft.dive.others = ["OBOE", "TUBA", "HARP", "CELLO"].map(String::from).to_vec();
            draft.dive.stage = StageChoice::of_key(stage);
            draft.dive.settle(1);
            let b = judge(&draft, Ask::Dial, &|| false).expect("dials");
            assert_eq!(b.home.len(), draft.dive.counts().len());
            assert!((b.shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{b:?}");
        }
    }

    #[test]
    fn a_stopped_balance_ends_at_once_and_only_a_stage_dive_has_one() {
        let draft = teams_sample();
        let t0 = Instant::now();
        assert!(judge(&draft, Ask::Dial, &|| true).is_ok());
        assert!(t0.elapsed().as_secs_f64() < 10.0);
        let boxing = Draft {
            game: Game::Boxing,
            ..draft
        };
        assert!(judge(&boxing, Ask::Dial, &|| false).is_err());
    }
}
