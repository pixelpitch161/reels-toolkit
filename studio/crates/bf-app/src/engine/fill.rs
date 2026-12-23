//! Stage Dive's setup sheet, the engine's side: `FillPlaces` (the auto fills, design 8.3: XF2 and XF3) and
//! `TestMatch` (the fairness line's test fights, design 8.2 and 8.4).
//!
//! Both run on a thread of their own, as Balance does ([`super::balance`]): a newer `FillPlaces` stops the fill
//! running, a newer `TestMatch` the test running, and a stopped one sends nothing (the flag is checked before every
//! test fight and right before the answer). Each command is answered once otherwise: `PlacesFilled` with the places
//! or words, `MatchTested` with the shares or words; so is a panic on the worker.
//!
//! **The fairness line** plays the match as set (kind, sides, stage, start squares, the clock of its tempo) from the
//! draft's fight file, on the seeds Balance tests a Stage Dive on: [`MATCH_TESTS`] from `BALANCE_SEED0`, so the line
//! and Balance (bf-cli `balance`, and the desk's) agree.
//!
//! **Auto: fairest** ([`fill_fairest`], XF2) takes each unlocked place the kind uses in order and tries every offered
//! fighter in it in [`FILL_TESTS`] test fights (the first of Balance's seeds), keeping the one nearest an even share
//! (ruling 62, [`unevenness`]); ties go to roster order. While a place is tried, the places before it hold what was
//! kept, a locked place its own fighter, and the open places after it stand in as their side's lead fighter (mixed
//! pairs) or are left out (a Free For All tries with the fighters placed so far, at least three). **Auto: same
//! family** ([`fill_same_family`], XF3) does the same from a smaller pool: a mixed pair's partner from its lead's
//! family; a Free For All's others each from a family not yet in the match. The families are the Stage Dive tables'
//! (`bf_stagedive::kit::Kit::family`). When a pool is empty (no other fighter of the family is offered, or more
//! places than families left) the place is filled as Auto: fairest fills it, from every offered fighter.
//!
//! A locked place keeps its fighter; every other place the kind uses is filled again (a place set by hand under an
//! auto fill is locked by the state). A fill never puts a fighter in the match twice: the pair, the locked places
//! and the places kept so far are not offered again. Only fighters with Stage Dive moves that the roster has
//! available are offered ([`offered`]), in roster order.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use bf_core::fightfile::Game;
use bf_stagedive::kit::{Kit, kit, no_moves};
use bf_stagedive::lineup::{Formation, Kind as DiveKind, formation};
use bf_stagedive::play::{CAUTION, Setup, WARM_UP};
use bf_stagedive::stage::{Sq, size_for};
use bf_stagedive::time::Clock;
use bf_story::{BALANCE_SEED0, Halt, dive_shares};

use super::{Ctx, content, convert};
use crate::model::draft::{Draft, Fill, Kind, Start};
use crate::seam::{Command, Event};

/// How many test fights an auto fill gives each fighter it tries in a place (XF2).
pub const FILL_TESTS: u64 = 60;

/// How many test fights the fairness line plays: Balance's count for a Stage Dive (design 8.4; bf-cli `balance`).
pub const MATCH_TESTS: u64 = 400;

/// A fill asked of a draft that is not a Stage Dive.
const NOT_A_DIVE: &str = "Only a Stage Dive has places to fill.";

/// How a fill or a test fights: how many test fights, on how many threads, and the flag that stops them.
pub struct Tests<'a> {
    /// Test fights per set-up, from `BALANCE_SEED0`.
    pub count: u64,
    /// Threads (0 counts as 1; the shares do not depend on it).
    pub workers: usize,
    /// Tested before every fight: `Halt::Cancelled` once set.
    pub cancel: &'a AtomicBool,
}

/// What this handler keeps between commands: the cancel flags of the fill and the test running now, if any.
#[derive(Default)]
pub struct State {
    filling: Option<Arc<AtomicBool>>,
    testing: Option<Arc<AtomicBool>>,
}

/// Takes `FillPlaces` or `TestMatch` and returns at once; the work goes to its own thread (`Ctx::spawn`).
pub fn handle(state: &mut State, ctx: &Ctx, command: Command) {
    match command {
        Command::FillPlaces { r#gen, draft } => {
            let fill = draft.dive.fill;
            let answer = move |places| Event::PlacesFilled { r#gen, fill, places };
            let job = ("engine: fill", "filling the places", FILL_TESTS);
            start(&mut state.filling, ctx, job, answer, move |tests| {
                places_for(&draft, tests)
            });
        }
        Command::TestMatch { r#gen, draft } => {
            let answer = move |shares| Event::MatchTested { r#gen, shares };
            let job = ("engine: test match", "testing the match", MATCH_TESTS);
            start(&mut state.testing, ctx, job, answer, move |tests| {
                test_match(&draft, tests)
            });
        }
        _ => {}
    }
}

/// Stops the work in `running`, then starts `work` on its own thread (named `name`, doing `what`) with `count` test
/// fights a set-up on the engine's threads, and sends its answer through `answer` unless it was stopped.
fn start<T, A, W>(running: &mut Option<Arc<AtomicBool>>, ctx: &Ctx, job: (&str, &str, u64), answer: A, work: W)
where
    T: Send + 'static,
    A: Fn(Result<T, String>) -> Event + Send + Sync + 'static,
    W: FnOnce(&Tests) -> Result<T, Halt> + Send + 'static,
{
    let (name, what, count) = job;
    if let Some(flag) = running.take() {
        flag.store(true, Ordering::SeqCst);
    }
    let cancel = ctx.cancel_flag();
    let flag = cancel.clone();
    let answer = Arc::new(answer);
    let on_panic = answer.clone();
    let started = ctx.spawn(
        name,
        what,
        move |ctx| {
            let tests = Tests {
                count,
                workers: ctx.workers(),
                cancel: &flag,
            };
            let result = work(&tests);
            if flag.load(Ordering::SeqCst) {
                return;
            }
            match result {
                Ok(out) => ctx.emit(answer(Ok(out))),
                Err(Halt::Failed(words)) => ctx.emit(answer(Err(words))),
                Err(Halt::Cancelled) => {}
            }
        },
        move |text| on_panic(Err(text)),
    );
    if started {
        *running = Some(cancel);
    }
}

/// Whether `draft` is a Stage Dive whose auto fill has places to fill: a place its kind uses says Add, and the fill
/// is Fairest or Same family (the autopilot's matches, Task 23c).
pub fn needs_fill(draft: &Draft) -> bool {
    draft.game == Game::StageDive
        && draft.dive.fill != Fill::Hand
        && draft.dive.places_in_use().iter().any(Option::is_none)
}

/// The places of the draft's auto fill, from the fighters [`offered`].
pub(crate) fn places_for(draft: &Draft, tests: &Tests) -> Result<Vec<String>, Halt> {
    if draft.game != Game::StageDive {
        return Err(Halt::Failed(NOT_A_DIVE.to_string()));
    }
    match draft.dive.fill {
        Fill::Fairest => fill_fairest(draft, &offered(), tests),
        Fill::SameFamily => fill_same_family(draft, &offered(), tests),
        Fill::Hand => Err(Halt::Failed(
            "These places are set by hand: choose Auto: fairest or Auto: same family to fill them.".to_string(),
        )),
    }
}

/// The fighters an auto fill may offer: the roster's available fighters with Stage Dive moves, in roster order.
pub fn offered() -> Vec<String> {
    (content::roster().fighters.into_iter())
        .filter(|f| f.available && f.has_moves(Game::StageDive))
        .map(|f| f.name)
        .collect()
}

/// Auto: fairest (XF2): one roster name for each place the kind uses, in order, a locked place keeping its own. See
/// the module's notes for the rules; `offered` is in roster order (a name without a Stage Dive row is never taken).
/// `Halt::Failed` holds a sentence.
pub fn fill_fairest(draft: &Draft, offered: &[String], tests: &Tests) -> Result<Vec<String>, Halt> {
    fill(draft, offered, tests, false)
}

/// Auto: same family (XF3): as [`fill_fairest`], each place from its family's fighters (see the module's notes).
pub fn fill_same_family(draft: &Draft, offered: &[String], tests: &Tests) -> Result<Vec<String>, Halt> {
    fill(draft, offered, tests, true)
}

/// How far the shares are from an even share (ruling 62): the largest gap between a side's share and `1/k` of `k`
/// sides. For two sides it is the gap of either side's share from 50 percent; in a Free For All the largest gap
/// over all fighters. The smaller, the fairer.
pub fn unevenness(shares: &[f64]) -> f64 {
    let even = 1.0 / shares.len().max(1) as f64;
    shares.iter().map(|s| (s - even).abs()).fold(0.0, f64::max)
}

/// The try nearest an even share (the smallest unevenness); of a tie, the first (tries come in roster order).
fn nearest<T>(tries: Vec<(f64, T)>) -> Option<T> {
    let mut best: Option<(f64, T)> = None;
    for (off, t) in tries {
        if best.as_ref().is_none_or(|(b, _)| off < *b) {
            best = Some((off, t));
        }
    }
    best.map(|(_, t)| t)
}

/// The fill, from every free offered fighter (`same_family` false) or from each place's family first.
fn fill(draft: &Draft, offered: &[String], tests: &Tests, same_family: bool) -> Result<Vec<String>, Halt> {
    let d = &draft.dive;
    if draft.game != Game::StageDive {
        return Err(Halt::Failed(NOT_A_DIVE.to_string()));
    }
    let count = d.place_count();
    let locked: Vec<Option<String>> = (0..count)
        .map(|i| d.places.get(i).filter(|p| p.locked).and_then(|p| p.name.clone()))
        .collect();
    // nobody is looked for beside a fighter that stays in the match and has no moves
    let staying: Vec<String> = (draft.fighters.iter().chain(locked.iter().flatten()))
        .cloned()
        .collect();
    if let Some(problem) = convert::no_moves(draft.game, &staying) {
        return Err(Halt::Failed(problem));
    }
    let offered: Vec<&'static Kit> = offered.iter().filter_map(|name| kit(name)).collect();
    let mut kept: Vec<String> = Vec::with_capacity(count);
    for i in 0..count {
        if let Some(name) = &locked[i] {
            kept.push(name.clone());
            continue;
        }
        let in_match: Vec<&str> = (draft.fighters.iter().chain(&kept).chain(locked.iter().flatten()))
            .map(String::as_str)
            .collect();
        let free: Vec<&'static Kit> = (offered.iter().copied())
            .filter(|k| !in_match.contains(&k.fighter))
            .collect();
        let family = if same_family {
            family_pool(draft, i, &in_match, &free)
        } else {
            Vec::new()
        };
        let pool = if family.is_empty() { free } else { family };
        let mut tries = Vec::with_capacity(pool.len());
        for k in pool {
            let sides = trial_sides(draft, &kept, &locked, i, k.fighter);
            let setup = setup_of(draft, &sides).map_err(|why| Halt::Failed(failed("auto fill", &why)))?;
            tries.push((unevenness(&shares_of(&setup, tests, "auto fill")?), k));
        }
        let Some(k) = nearest(tries) else {
            return Err(Halt::Failed(format!(
                "No fighter with Stage Dive moves is left for place {}: add one by hand.",
                i + 1
            )));
        };
        kept.push(k.fighter.to_string());
    }
    Ok(kept)
}

/// Same family's pool for place `place` out of `free`: a mixed pair's partner from its lead's family; a Free For
/// All's fighter from a family nobody in the match (`in_match`) is from.
fn family_pool(draft: &Draft, place: usize, in_match: &[&str], free: &[&'static Kit]) -> Vec<&'static Kit> {
    match draft.dive.kind {
        Kind::Pairs => {
            let lead = kit(&draft.fighters[place.min(1)]).map(|k| k.family);
            free.iter().copied().filter(|k| Some(k.family) == lead).collect()
        }
        Kind::FreeForAll => {
            let families: Vec<_> = in_match.iter().filter_map(|name| kit(name)).map(|k| k.family).collect();
            free.iter().copied().filter(|k| !families.contains(&k.family)).collect()
        }
        Kind::Duel | Kind::Squads => Vec::new(),
    }
}

/// The sides of a try of `name` in place `place`: the places before it as `kept`, the locked ones after it as they
/// are, the open ones after it the side's lead (mixed pairs) or left out (a Free For All).
fn trial_sides(
    draft: &Draft,
    kept: &[String],
    locked: &[Option<String>],
    place: usize,
    name: &str,
) -> Vec<Vec<String>> {
    let [a, b] = draft.fighters.clone();
    let at = |j: usize| -> Option<String> {
        match j.cmp(&place) {
            std::cmp::Ordering::Less => kept.get(j).cloned(),
            std::cmp::Ordering::Equal => Some(name.to_string()),
            std::cmp::Ordering::Greater => locked.get(j).cloned().flatten(),
        }
    };
    match draft.dive.kind {
        Kind::Pairs => {
            let partner = |j: usize, lead: &String| at(j).unwrap_or_else(|| lead.clone());
            vec![vec![a.clone(), partner(0, &a)], vec![b.clone(), partner(1, &b)]]
        }
        _ => [Some(a), Some(b)]
            .into_iter()
            .chain((0..locked.len()).map(at))
            .flatten()
            .map(|name| vec![name])
            .collect(),
    }
}

/// The set-up of a try: the draft's kind, stage (Auto: the size for the head count) and start on the clock of its
/// tempo, with `sides`. The draft's own squares (the dice's or the hand's) when the line-up is the draft's head
/// count, else the start's preset (Line for the dice and by hand; a Free For All is always Ring). Built field by
/// field: a mixed pair's stand-in (its lead twice) is no line-up `Setup::new` takes.
fn setup_of(draft: &Draft, sides: &[Vec<String>]) -> Result<Setup, String> {
    let d = &draft.dive;
    let kind = DiveKind::from_word(d.kind.word()).ok_or_else(|| format!("{} is no kind of match", d.kind.word()))?;
    let sides: Vec<Vec<&'static Kit>> = (sides.iter())
        .map(|side| {
            (side.iter())
                .map(|name| kit(name).ok_or_else(|| no_moves(name)))
                .collect()
        })
        .collect::<Result<_, _>>()?;
    let counts: Vec<u8> = sides.iter().map(|s| s.len() as u8).collect();
    let heads: usize = sides.iter().map(Vec::len).sum();
    let stage = d.stage.unwrap_or_else(|| size_for(heads));
    let preset = match d.start {
        Start::Wall => Formation::Wall,
        Start::Arrow => Formation::Arrow,
        Start::Ring => Formation::Ring,
        Start::Line | Start::Dice(_) | Start::Hand(_) => Formation::Line,
    };
    let squares = match &d.start {
        Start::Dice(own) | Start::Hand(own) if own.len() == heads && d.side_counts() == counts => {
            own.iter().map(|&[c, r]| Sq::new(c as i8, r as i8)).collect()
        }
        _ => formation(stage, &counts, preset),
    };
    Ok(Setup {
        kind,
        sides,
        stage,
        squares,
        clock: Clock::of_tempo(draft.tempo_bpm()),
        seed: 0,
        caution: CAUTION,
        warm_up: WARM_UP,
    })
}

/// Each side's share of the set-up's decided test fights, in side order. `what` names the work in a failure's
/// sentence.
fn shares_of(setup: &Setup, tests: &Tests, what: &str) -> Result<Vec<f64>, Halt> {
    let seeds = BALANCE_SEED0..BALANCE_SEED0 + tests.count;
    match dive_shares(setup, seeds, tests.workers, tests.cancel) {
        Ok(s) => Ok(s.per_side),
        Err(Halt::Failed(why)) => Err(Halt::Failed(failed(what, &why))),
        Err(Halt::Cancelled) => Err(Halt::Cancelled),
    }
}

/// "The auto fill could not finish: ...", as a sentence.
fn failed(what: &str, why: &str) -> String {
    super::balance::failed(what, why)
}

/// The fairness line: each side's share of the wins (a Free For All fighter by fighter, in `settings(..).sides`
/// order, adding up to 1) in `tests.count` test fights of the match as set, from the draft's fight file as Balance
/// plays it. `Halt::Failed` holds a sentence: the match is not ready (a place says Add), or no test fight ended by
/// K.O.
pub fn test_match(draft: &Draft, tests: &Tests) -> Result<Vec<f64>, Halt> {
    if draft.game != Game::StageDive {
        return Err(Halt::Failed(
            "Only a Stage Dive has test fights for its match.".to_string(),
        ));
    }
    let ff = convert::fight_file(draft).map_err(Halt::Failed)?;
    let setup = Setup::from_fight_file(&ff, 0).map_err(|e| Halt::Failed(failed("test fights", &e.to_string())))?;
    let shares = shares_of(&setup, tests, "test fights")?;
    if shares.iter().sum::<f64>() <= 0.0 {
        return Err(Halt::Failed(
            "None of the test fights ended in a K.O., so this match cannot be judged.".to_string(),
        ));
    }
    Ok(shares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::tests::starting_draft;
    use crate::model::draft::Place;

    /// A Stage Dive of FLUTE vs TROMBONE (the starting pair) of `kind`.
    fn dive(kind: Kind) -> Draft {
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = kind;
        d
    }

    fn locked(name: &str) -> Place {
        Place {
            name: Some(name.to_string()),
            locked: true,
        }
    }

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|n| n.to_string()).collect()
    }

    fn few<'a>(count: u64, cancel: &'a AtomicBool) -> Tests<'a> {
        Tests {
            count,
            workers: 2,
            cancel,
        }
    }

    fn family(name: &str) -> bf_stagedive::kit::Family {
        kit(name).map(|k| k.family).expect("a Stage Dive row")
    }

    /// Ruling 62: for two sides the gap from 50 percent; in a Free For All the largest gap from an even share.
    #[test]
    fn nearest_an_even_share() {
        assert!((unevenness(&[0.45, 0.55]) - 0.05).abs() < 1e-12);
        assert!((unevenness(&[0.1, 0.3, 0.3, 0.3]) - 0.15).abs() < 1e-12);
        assert!(unevenness(&[0.25; 4]) < 1e-12);
        // the nearest is kept; a tie goes to the first tried (roster order)
        assert_eq!(nearest(vec![(0.2, "A"), (0.05, "B"), (0.1, "C")]), Some("B"));
        assert_eq!(nearest(vec![(0.1, "A"), (0.05, "B"), (0.05, "C")]), Some("B"));
        assert_eq!(nearest::<&str>(Vec::new()), None);
    }

    /// While a place is tried, the open places after it stand in as their side's lead (mixed pairs) or are left out
    /// (a Free For All); kept and locked places are as they are.
    #[test]
    fn a_try_stands_in_for_the_open_places() {
        let d = dive(Kind::Pairs);
        let open = vec![None, None];
        assert_eq!(
            trial_sides(&d, &[], &open, 0, "OBOE"),
            [names(&["FLUTE", "OBOE"]), names(&["TROMBONE", "TROMBONE"])]
        );
        assert_eq!(
            trial_sides(&d, &names(&["OBOE"]), &open, 1, "TUBA"),
            [names(&["FLUTE", "OBOE"]), names(&["TROMBONE", "TUBA"])]
        );
        let mut d = dive(Kind::FreeForAll);
        d.dive.players = 6;
        let some = vec![None, None, Some("HARP".to_string()), None];
        assert_eq!(
            trial_sides(&d, &[], &some, 0, "OBOE"),
            [["FLUTE"], ["TROMBONE"], ["OBOE"], ["HARP"]].map(|s| names(&s))
        );
        assert_eq!(
            trial_sides(&d, &names(&["OBOE", "TUBA", "HARP"]), &some, 3, "CELLO").len(),
            6
        );
    }

    /// XF2: a locked place keeps its fighter, every other place is filled from the offered fighters, never with one
    /// already in the match, each the fighter nearest an even share of those tried (ties to roster order).
    #[test]
    fn fill_fairest_keeps_locked_places() {
        let cancel = AtomicBool::new(false);
        let mut d = dive(Kind::Pairs);
        d.dive.fill = Fill::Fairest;
        d.dive.places = vec![Place::default(), locked("TUBA")];
        let offered = names(&["FLUTE", "TUBA", "CLARINET", "OBOE", "TRUMPET"]);
        let places = fill_fairest(&d, &offered, &few(6, &cancel)).expect("filled");
        assert_eq!(places.len(), 2);
        assert_eq!(places[1], "TUBA", "locked");
        assert!(
            ["CLARINET", "OBOE", "TRUMPET"].contains(&places[0].as_str()),
            "{places:?}"
        );
        // the one kept is the nearest an even share, the first of a tie
        let off = |name: &str| {
            let sides = [names(&["FLUTE", name]), names(&["TROMBONE", "TUBA"])];
            unevenness(&shares_of(&setup_of(&d, &sides).unwrap(), &few(6, &cancel), "t").unwrap())
        };
        let best = ["CLARINET", "OBOE", "TRUMPET"]
            .into_iter()
            .fold(None::<(f64, &str)>, |b, n| match b {
                Some((o, _)) if o <= off(n) => b,
                _ => Some((off(n), n)),
            });
        assert_eq!(Some(places[0].as_str()), best.map(|b| b.1));

        // a Free For All: the locked place kept where it is
        let mut d = dive(Kind::FreeForAll);
        d.dive.fill = Fill::Fairest;
        d.dive.players = 5;
        d.dive.places = vec![Place::default(), locked("HARP"), Place::default()];
        let places = fill_fairest(&d, &names(&["HARP", "OBOE", "TUBA", "CELLO"]), &few(4, &cancel)).expect("filled");
        assert_eq!(places.len(), 3);
        assert_eq!(places[1], "HARP");
        assert!(
            !places.contains(&"FLUTE".to_string()) && places[0] != places[2],
            "{places:?}"
        );
    }

    /// XF3: a mixed pair's partner comes from its lead's family; a Free For All's others each from a family not yet
    /// in the match. A place whose family has nobody left is filled as Auto: fairest fills it.
    #[test]
    fn fill_same_family() {
        let cancel = AtomicBool::new(false);
        let offered = offered();
        let mut d = dive(Kind::Pairs);
        d.dive.fill = Fill::SameFamily;
        let places = super::fill_same_family(&d, &offered, &few(2, &cancel)).expect("filled");
        assert_eq!(places.len(), 2);
        assert_eq!(family(&places[0]), family("FLUTE"), "{places:?}");
        assert_eq!(family(&places[1]), family("TROMBONE"), "{places:?}");
        assert!(!places.contains(&"FLUTE".to_string()) && !places.contains(&"TROMBONE".to_string()));

        let mut d = dive(Kind::FreeForAll);
        d.dive.fill = Fill::SameFamily;
        d.dive.players = 6;
        let places = super::fill_same_family(&d, &offered, &few(2, &cancel)).expect("filled");
        let mut families: Vec<_> = ["FLUTE", "TROMBONE"].iter().map(|n| family(n)).collect();
        families.extend(places.iter().map(|n| family(n)));
        let mut apart = families.clone();
        apart.sort();
        apart.dedup();
        assert_eq!(apart.len(), families.len(), "one from each other family: {places:?}");

        // nobody left of the flute's family: the place is filled from everyone offered
        let mut d = dive(Kind::Pairs);
        d.dive.fill = Fill::SameFamily;
        let places =
            super::fill_same_family(&d, &names(&["FLUTE", "CELLO", "TUBA"]), &few(2, &cancel)).expect("filled");
        assert_eq!(places.len(), 2);
        assert!(
            places.iter().all(|n| ["CELLO", "TUBA"].contains(&n.as_str())),
            "{places:?}"
        );
    }

    /// A fighter without a Stage Dive row is never offered, and never taken when it is.
    #[test]
    fn auto_fill_skips_fighters_without_rows() {
        // offered: the roster's available fighters that have a row, in roster order
        let roster = content::roster();
        let want: Vec<String> = (roster.fighters.iter())
            .filter(|f| f.available && kit(&f.name).is_some())
            .map(|f| f.name.clone())
            .collect();
        assert_eq!(offered(), want);
        assert!(!offered().contains(&"TARGET DUMMY".to_string()));

        // a name without a row handed in is never taken
        let cancel = AtomicBool::new(false);
        let mut d = dive(Kind::Pairs);
        d.dive.fill = Fill::Fairest;
        assert!(kit("TARGET DUMMY").is_none());
        let list = names(&["TARGET DUMMY", "OBOE", "TUBA"]);
        let places = fill_fairest(&d, &list, &few(2, &cancel)).expect("filled");
        assert_eq!(places.len(), 2);
        assert!(
            places.iter().all(|n| ["OBOE", "TUBA"].contains(&n.as_str())),
            "{places:?}"
        );
        // nobody with a row left: in words
        let Err(Halt::Failed(words)) = fill_fairest(&d, &list[..1], &few(2, &cancel)) else {
            panic!("a place with nobody to fill it");
        };
        assert_eq!(
            words,
            "No fighter with Stage Dive moves is left for place 1: add one by hand."
        );
    }

    /// The fairness line: a share for each side in `settings(..).sides` order (a Free For All's fighter by
    /// fighter), adding up to 1: the shares of the fight file's set-up as Balance plays it.
    #[test]
    fn test_match_shares_follow_the_sides() {
        let cancel = AtomicBool::new(false);
        let mut d = dive(Kind::Pairs);
        d.dive.places = vec![locked("OBOE"), locked("TUBA")];
        let shares = test_match(&d, &few(12, &cancel)).expect("tested");
        assert_eq!(shares.len(), 2);
        assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{shares:?}");
        let ff = convert::fight_file(&d).unwrap();
        let setup = Setup::from_fight_file(&ff, 0).unwrap();
        assert_eq!(setup.sides[1][1].fighter, "TUBA", "the sides' order");
        let seeds = BALANCE_SEED0..BALANCE_SEED0 + 12;
        assert_eq!(shares, dive_shares(&setup, seeds, 1, &cancel).unwrap().per_side);

        let mut d = dive(Kind::FreeForAll);
        d.dive.players = 4;
        d.dive.start = Start::Ring;
        d.dive.places = vec![locked("OBOE"), locked("TUBA")];
        let shares = test_match(&d, &few(12, &cancel)).expect("tested");
        assert_eq!(shares.len(), 4, "fighter by fighter");
        assert!((shares.iter().sum::<f64>() - 1.0).abs() < 1e-9, "{shares:?}");

        // a place that says Add: in words
        d.dive.places[1] = Place::default();
        let Err(Halt::Failed(words)) = test_match(&d, &few(12, &cancel)) else {
            panic!("an empty place");
        };
        assert!(words.contains("pick a fighter where it says Add"), "{words}");
    }
}
