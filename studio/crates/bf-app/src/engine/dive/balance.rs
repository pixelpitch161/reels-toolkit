//! A Stage Dive's Balance (design 8.4): the match as set (kind, sides, stage, start squares, the clock of its tempo),
//! played from the draft's fight file on [`TESTS`] seeds from `BALANCE_SEED0`, as `ballfight balance` and the setup
//! sheet's fairness line play it. Fair is each side winning 40 to 60 percent of the decided test matches, or in a Free
//! For All each fighter within 7 points of an even share (`bf_story::dive_shares`).
//!
//! No handicap: when a squad's side wins under 40 percent, Balance takes BL2's one step
//! (`bf_story::balance_squads_from`: the weaker side one more, or the stronger one fewer when the weaker is at four;
//! the stage and the squares following) and tests again. Fair then, the step is the answer
//! ([`DiveBalance::step`], the draft's match as the step made it); still unfair, or a step that can't be made, the
//! squads can't be made. An unfair one on one or mixed pairs can't be made as Stage Dive (the request waits for
//! boxing or Bar Fight); an unfair Free For All can't be made until its places change.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use bf_core::fightfile::Game;
use bf_stagedive::lineup::Kind;
use bf_stagedive::play::Setup;
use bf_story::{BALANCE_SEED0, Halt, Shares, balance_squads_from, dive_shares};

use crate::engine::fill::{MATCH_TESTS, Tests};
use crate::engine::{Ctx, convert};
use crate::model::Gen;
use crate::model::balance::DiveBalance;
use crate::model::draft::{DiveDraft, Draft, Start};
use crate::seam::Event;

/// How many test matches Balance plays a test: the fairness line's count (design 8.4; bf-cli `balance`).
pub const TESTS: u64 = MATCH_TESTS;

/// `AutoBalance` (`step`: BL2 may change the match) or `Measure` (the match as it stands) of a Stage Dive draft, on
/// the engine's threads: `Event::DiveBalanced`, or `Event::BalanceFailed` in words when the match cannot be played.
/// A stopped run sends nothing.
pub fn run(ctx: &Ctx, r#gen: Gen, draft: &Draft, cancel: &AtomicBool, step: bool) {
    let tests = Tests {
        count: TESTS,
        workers: ctx.workers(),
        cancel,
    };
    let event = match judge(draft, &tests, step) {
        Ok(balance) => Event::DiveBalanced { r#gen, balance },
        Err(Halt::Cancelled) => return,
        Err(Halt::Failed(text)) => Event::BalanceFailed { r#gen, text },
    };
    if !cancel.load(Ordering::SeqCst) {
        ctx.emit(event);
    }
}

/// Balance of the draft's Stage Dive (see the module's notes); `step` lets BL2 change an unfair squad. `Halt::Failed`
/// holds a sentence: the draft is not a Stage Dive, a place says Add, or a match broke off.
pub fn judge(draft: &Draft, tests: &Tests, step: bool) -> Result<DiveBalance, Halt> {
    let t0 = Instant::now();
    if draft.game != Game::StageDive {
        return Err(Halt::Failed(
            "Only a Stage Dive is balanced by its test matches.".to_string(),
        ));
    }
    let ff = convert::fight_file(draft).map_err(Halt::Failed)?;
    let setup = Setup::from_fight_file(&ff, 0).map_err(|e| Halt::Failed(failed(&e.to_string())))?;
    let first = shares(&setup, tests)?;
    let answer = |s: Shares, step: Option<DiveDraft>, why: Option<String>| DiveBalance {
        shares: s.per_side,
        no_ko: s.no_ko,
        fights: u32::try_from(tests.count).unwrap_or(u32::MAX),
        fair: s.fair,
        step,
        why,
        seconds: t0.elapsed().as_secs_f64(),
    };
    if first.fair {
        return Ok(answer(first, None, None));
    }
    let tried = if step {
        balance_squads_from(&setup, &first, &ff.dive.start, ff.seed.unwrap_or(0))
    } else {
        None
    };
    let Some(stepped) = tried else {
        let why = why_not(setup.kind, &first, step, false);
        return Ok(answer(first, None, Some(why)));
    };
    let second = shares(&stepped, tests)?;
    if second.fair {
        return Ok(answer(second, Some(step_draft(&draft.dive, &stepped)), None));
    }
    let why = why_not(setup.kind, &first, step, true);
    Ok(answer(first, None, Some(why)))
}

/// The test matches of `setup`, on `tests`'s seeds from `BALANCE_SEED0`.
fn shares(setup: &Setup, tests: &Tests) -> Result<Shares, Halt> {
    let seeds = BALANCE_SEED0..BALANCE_SEED0 + tests.count;
    match dive_shares(setup, seeds, tests.workers, tests.cancel) {
        Err(Halt::Failed(why)) => Err(Halt::Failed(failed(&why))),
        other => other,
    }
}

/// "The balance could not finish: ...", as a sentence.
fn failed(why: &str) -> String {
    crate::engine::balance::failed("balance", why)
}

/// Why an unfair match can't be made as Stage Dive, as a clause (design 8.4). `step` says whether Balance could
/// take BL2's step, `tried` whether it did (and the match stayed unfair).
fn why_not(kind: Kind, first: &Shares, step: bool, tried: bool) -> String {
    if first.per_side.iter().sum::<f64>() <= 0.0 {
        return "none of the test matches ended in a K.O.".to_string();
    }
    match kind {
        Kind::Duel => "the one on one isn't fair, so the request waits for boxing or Bar Fight".to_string(),
        Kind::Pairs => "the mixed pairs aren't fair; other partners or an auto fill may make them fair, or the \
                        request waits for boxing or Bar Fight"
            .to_string(),
        Kind::Squads if tried => "the squads are still uneven after Balance gave one side one more (or the other \
                                  one fewer)"
            .to_string(),
        Kind::Squads if step => {
            "the squads are uneven, and these head counts leave Balance no step to take".to_string()
        }
        Kind::Squads => "the squads are uneven".to_string(),
        Kind::FreeForAll => "the Free For All isn't fair until its places change".to_string(),
    }
}

/// The draft's match as BL2's step `stepped` made it: the squads' new head counts; the stage on Auto stays Auto
/// (the step's stage is the size for the new head count), a stage set by hand becomes the step's; the start keeps
/// its kind with the step's squares (a preset whose squares the step kept, the preset itself; one whose squares it
/// could not keep, those squares as moved from it).
pub fn step_draft(dive: &DiveDraft, stepped: &Setup) -> DiveDraft {
    let mut out = dive.clone();
    let count = |side: usize| {
        stepped
            .sides
            .get(side)
            .map_or(0, |s| u8::try_from(s.len()).unwrap_or(u8::MAX))
    };
    out.counts = [count(0), count(1)];
    out.stage = dive.stage.map(|_| stepped.stage);
    let squares: Vec<[u8; 2]> = (stepped.squares.iter())
        .map(|q| [u8::try_from(q.c).unwrap_or(0), u8::try_from(q.r).unwrap_or(0)])
        .collect();
    match &dive.start {
        Start::Dice(_) => out.start = Start::Dice(squares),
        Start::Hand(_) => out.start = Start::Hand(squares),
        Start::Line | Start::Wall | Start::Arrow | Start::Ring => {
            if out.squares() != squares {
                out.moved_from = out.choice();
                out.start = Start::Hand(squares);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::starting_draft;
    use crate::model::draft::Kind as DraftKind;
    use bf_stagedive::lineup::{Formation, formation};
    use bf_stagedive::stage::size_for;

    /// A Stage Dive of FLUTE vs TROMBONE (the starting pair) of `kind`.
    fn dive(kind: DraftKind) -> Draft {
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = kind;
        d
    }

    /// Shares that say side `weak` of two wins 26 percent.
    fn weak(side: usize) -> Shares {
        let mut per_side = vec![0.74, 0.74];
        per_side[side] = 0.26;
        Shares {
            per_side,
            no_ko: 0.0,
            fair: false,
            fits: 0,
        }
    }

    /// The set-up the draft's fight file plays.
    fn setup_of(d: &Draft) -> Setup {
        Setup::from_fight_file(&convert::fight_file(d).expect("a fight file"), 0).expect("a set-up")
    }

    /// The draft as `step_draft` made it plays exactly the step's set-up.
    fn plays_the_step(d: &Draft, stepped: &Setup) {
        let mut after = d.clone();
        after.dive = step_draft(&d.dive, stepped);
        let s = setup_of(&after);
        let names = |s: &Setup| -> Vec<Vec<&str>> {
            s.sides
                .iter()
                .map(|side| side.iter().map(|k| k.fighter).collect())
                .collect()
        };
        assert_eq!(names(&s), names(stepped));
        assert_eq!((s.stage, &s.squares), (stepped.stage, &stepped.squares));
    }

    /// BL2: a squad side under 40 percent gets one more; the stage follows the head count (3 v 3 on 7 x 7 becomes
    /// 4 v 3, still 7 x 7; 2 v 2 on 6 x 6 becomes 3 v 2 on 7 x 7), the preset's squares are the preset's for the new
    /// line-up, and the draft the answer carries plays that set-up.
    #[test]
    fn bl2_adds_one_to_the_weaker_squad() {
        let d = dive(DraftKind::Squads);
        let setup = setup_of(&d);
        let stepped = balance_squads_from(&setup, &weak(0), "line", 0).expect("a step");
        assert_eq!([stepped.sides[0].len(), stepped.sides[1].len()], [4, 3]);
        assert_eq!(stepped.sides[0][3].fighter, "FLUTE");
        assert_eq!(stepped.stage, size_for(7));
        assert_eq!(stepped.squares, formation(stepped.stage, &[4, 3], Formation::Line));
        let after = step_draft(&d.dive, &stepped);
        assert_eq!((after.counts, after.stage, &after.start), ([4, 3], None, &Start::Line));
        plays_the_step(&d, &stepped);

        // the right side, from 2 v 2 (6 x 6) to 2 v 3 (7 x 7), from Arrow
        let mut d = dive(DraftKind::Squads);
        d.dive.counts = [2, 2];
        d.dive.start = Start::Arrow;
        let setup = setup_of(&d);
        assert_eq!(setup.stage, 6);
        let stepped = balance_squads_from(&setup, &weak(1), "arrow", 0).expect("a step");
        assert_eq!(step_draft(&d.dive, &stepped).counts, [2, 3]);
        assert_eq!(stepped.stage, 7);
        assert_eq!(step_draft(&d.dive, &stepped).start, Start::Arrow);
        plays_the_step(&d, &stepped);

        // the dice's squares on a stage that keeps its size: kept, the extra fighter on a free square of its half
        let mut d = dive(DraftKind::Squads);
        d.dive.start_from(crate::model::draft::StartChoice::Dice, 7);
        let setup = setup_of(&d);
        let stepped = balance_squads_from(&setup, &weak(1), "dice", 0).expect("a step");
        let after = step_draft(&d.dive, &stepped);
        assert!(
            matches!(&after.start, Start::Dice(sq) if sq.len() == 7),
            "{:?}",
            after.start
        );
        plays_the_step(&d, &stepped);
    }

    /// BL2: a weaker side already at four can't grow, so the other side has one fewer (4 v 4 becomes 4 v 3); a
    /// stage set by hand becomes the step's.
    #[test]
    fn bl2_removes_one_when_at_four() {
        let mut d = dive(DraftKind::Squads);
        d.dive.counts = [4, 4];
        d.dive.stage = Some(8);
        let setup = setup_of(&d);
        let stepped = balance_squads_from(&setup, &weak(0), "line", 0).expect("a step");
        assert_eq!([stepped.sides[0].len(), stepped.sides[1].len()], [4, 3]);
        let after = step_draft(&d.dive, &stepped);
        assert_eq!((after.counts, after.stage), ([4, 3], Some(size_for(7))));
        plays_the_step(&d, &stepped);
        // no step for anything but squads
        let duel = setup_of(&dive(DraftKind::Duel));
        assert!(balance_squads_from(&duel, &weak(0), "line", 0).is_none());
    }

    /// Why an unfair match can't be made, by kind (design 8.4).
    #[test]
    fn why_by_kind() {
        let w = weak(0);
        assert_eq!(
            why_not(Kind::Duel, &w, true, false),
            "the one on one isn't fair, so the request waits for boxing or Bar Fight"
        );
        assert!(why_not(Kind::Pairs, &w, true, false).contains("other partners or an auto fill"));
        assert!(why_not(Kind::FreeForAll, &w, true, false).contains("until its places change"));
        assert!(why_not(Kind::Squads, &w, true, true).starts_with("the squads are still uneven"));
        assert_eq!(why_not(Kind::Squads, &w, false, false), "the squads are uneven");
        let none = Shares {
            per_side: vec![0.0, 0.0],
            no_ko: 1.0,
            fair: false,
            fits: 0,
        };
        assert_eq!(
            why_not(Kind::Duel, &none, true, false),
            "none of the test matches ended in a K.O."
        );
    }

    /// An unfair one on one is "Can't make as Stage Dive": no step, the words say the request waits for boxing or
    /// Bar Fight. Found by the real engine: of the fighters with a Stage Dive row, the first opponent whose one on
    /// one with the Flute is unfair on Balance's 400.
    #[test]
    fn duel_unfair_cant_make() {
        let cancel = AtomicBool::new(false);
        let tests = |count| Tests {
            count,
            workers: 4,
            cancel: &cancel,
        };
        let mut d = dive(DraftKind::Duel);
        let opponents: Vec<String> = crate::engine::fill::offered();
        let unfair = opponents.iter().filter(|n| n.as_str() != "FLUTE").find_map(|n| {
            d.fighters[1] = n.clone();
            let b = judge(&d, &tests(TESTS), true).expect("judged");
            (!b.fair).then_some(b)
        });
        let b = unfair.expect("some one on one with the Flute is unfair");
        eprintln!("unfair duel: FLUTE vs {}: {:?}", d.fighters[1], b.shares);
        assert_eq!(b.step, None, "a one on one has no step");
        assert_eq!(b.fights, 400);
        assert_eq!(
            b.why.as_deref(),
            Some("the one on one isn't fair, so the request waits for boxing or Bar Fight")
        );
        assert!(!bf_story::fair_shares(&b.shares, false));
        // the fairness line's shares of the same match are Balance's
        let line = crate::engine::fill::test_match(&d, &tests(TESTS)).expect("tested");
        assert_eq!(line, b.shares);
    }

    /// The engine's `AutoBalance` of a Stage Dive answers `DiveBalanced` with Balance's verdict, BL2's step
    /// allowed; its `Measure` tests the match as it stands. The starting pair's squads of three (Flutes against
    /// Trombones) are unfair; the step gives the Flutes one more, 4 v 3, which plays fair, and is the answer.
    #[test]
    fn the_engine_balances_a_stage_dive() {
        use crate::engine::{test_engine, wait_for};
        use crate::seam::Command;
        let cancel = AtomicBool::new(false);
        let tests = Tests {
            count: TESTS,
            workers: 2,
            cancel: &cancel,
        };
        let d = dive(DraftKind::Squads);
        let (engine, root) = test_engine();
        let answer = |engine: &crate::seam::EngineHandle| {
            let e = wait_for(engine, 120.0, |e| {
                assert!(
                    !matches!(e, Event::Problem { .. } | Event::BalanceFailed { .. }),
                    "{e:?}"
                );
                matches!(e, Event::DiveBalanced { .. })
            });
            let Event::DiveBalanced { r#gen, balance } = e else {
                unreachable!()
            };
            (
                r#gen,
                DiveBalance {
                    seconds: 0.0,
                    ..balance
                },
            )
        };
        let mine = |d: &Draft, step| DiveBalance {
            seconds: 0.0,
            ..judge(d, &tests, step).expect("judged")
        };
        engine.send(Command::AutoBalance {
            r#gen: 6,
            draft: d.clone(),
        });
        let (r#gen, balanced) = answer(&engine);
        eprintln!("FLUTE x3 v TROMBONE x3: {balanced:?}");
        assert_eq!((r#gen, &balanced), (6, &mine(&d, true)));
        let stepped = balanced.step.clone().expect("BL2's step");
        assert!(balanced.fair && balanced.why.is_none());
        assert_eq!(
            (stepped.counts, stepped.stage, &stepped.start),
            ([4, 3], None, &Start::Line)
        );
        let mut after = d.clone();
        after.dive = stepped;
        let tested = mine(&after, false);
        assert!(tested.fair);
        assert_eq!(
            tested.shares, balanced.shares,
            "the answer's shares are the step's match's"
        );
        // Measure: the match as it stands, unfair, no step
        engine.send(Command::Measure {
            r#gen: 7,
            draft: d.clone(),
        });
        let (r#gen, measured) = answer(&engine);
        assert_eq!((r#gen, &measured), (7, &mine(&d, false)));
        assert!(!measured.fair && measured.step.is_none());
        assert_eq!(measured.why.as_deref(), Some("the squads are uneven"));
        engine.send(Command::Shutdown);
        std::fs::remove_dir(&root).expect("the engine left its temp folder empty");
    }

    /// Words, not a panic, for a draft that is no Stage Dive or whose place says Add.
    #[test]
    fn a_match_that_cannot_be_played_is_words() {
        let cancel = AtomicBool::new(false);
        let tests = Tests {
            count: 4,
            workers: 1,
            cancel: &cancel,
        };
        let Err(Halt::Failed(words)) = judge(&starting_draft(), &tests, true) else {
            panic!("boxing is not balanced here");
        };
        assert_eq!(words, "Only a Stage Dive is balanced by its test matches.");
        let Err(Halt::Failed(words)) = judge(&dive(DraftKind::Pairs), &tests, true) else {
            panic!("a place says Add");
        };
        assert!(words.contains("pick a fighter where it says Add"), "{words}");
    }
}
