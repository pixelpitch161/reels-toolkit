//! A Stage Dive's seeds for Find fights and the finder: each seed's match played from the draft's fight file and
//! judged against Stage Dive's beat sheet (`bf_story::fight_dive`, `DiveSheet`), for `bf_story::search_by`. The
//! cache's key is the fight file's search key, which for a Stage Dive holds the game and the match (kind, sides,
//! stage, start, squares), so the caches of two games or two matches of one pair never mix.

use bf_core::fightfile::Game;
use bf_stagedive::play::Setup;
use bf_story::{DiveSheet, fight_dive};

use crate::engine::convert;
use crate::engine::search::{Seeded, search_key};
use crate::model::draft::Draft;

/// The draft's Stage Dive as the search fights it: its key, when the fight starts (turn 1's start, after the line-up
/// card), the winners left counted as they are, and the match of a seed; or why it cannot be searched, in words.
pub(crate) fn seeded(draft: &Draft) -> Result<Seeded, String> {
    let ff = convert::fight_file(draft)?;
    let setup = Setup::from_fight_file(&ff, 0)
        .map_err(|e| convert::plain(&format!("this match cannot be searched yet: {e}")))?;
    let sheet = DiveSheet::new();
    Ok(Seeded {
        key: search_key(&ff),
        t_fight: setup.clock.t_aim(1),
        hp_x: 1.0,
        game: Game::StageDive,
        fight: Box::new(move |seed| fight_dive(&setup.with_seed(seed), &sheet)),
    })
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Game;

    use std::sync::Arc;

    use super::*;
    use crate::engine::search::{applied, rows, seeded as any_seeded};
    use crate::engine::tests::starting_draft;
    use crate::engine::{EngineConfig, spawn, wait_for};
    use crate::model::draft::{Kind, Place, Start};
    use crate::model::shortlist::{FilterSpec, SearchState};
    use crate::seam::{Command, Event};
    use crate::store::Paths;

    fn dive(kind: Kind) -> Draft {
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = kind;
        d
    }

    fn key(d: &Draft) -> String {
        any_seeded(d, &FilterSpec::default())
            .map(|s| s.key)
            .expect("searchable")
    }

    /// The search key holds the game and the match: boxing and a Stage Dive of the same pair differ, and so do two
    /// matches of one Stage Dive (another kind, head count, stage, start or place); the same match is the same key.
    #[test]
    fn the_search_key_holds_the_game_and_the_match() {
        let boxing = starting_draft();
        let squads = dive(Kind::Squads);
        assert_ne!(key(&boxing), key(&squads));
        assert!(
            key(&squads).contains("|game=stage_dive|kind=squads|"),
            "{}",
            key(&squads)
        );
        assert_eq!(key(&squads), key(&squads.clone()));

        let mut other = Vec::new();
        other.push(dive(Kind::Duel));
        let mut d = dive(Kind::Squads);
        d.dive.counts = [4, 3];
        other.push(d);
        let mut d = dive(Kind::Squads);
        d.dive.stage = Some(8);
        other.push(d);
        let mut d = dive(Kind::Squads);
        d.dive.start = Start::Wall;
        other.push(d);
        for d in &other {
            assert_ne!(key(d), key(&squads), "{:?}", d.dive);
        }
        let place = |name: &str| Place {
            name: Some(name.to_string()),
            locked: true,
        };
        let mut a = dive(Kind::Pairs);
        a.dive.places = vec![place("OBOE"), place("TUBA")];
        let mut b = a.clone();
        b.dive.places[1] = place("CELLO");
        assert_ne!(key(&a), key(&b));
    }

    /// Find fights on a Stage Dive desk (the real engine, a small search): the shortlist holds fits of Stage Dive's
    /// beat sheet, each the match of its seed as `fight_dive` judges it, and the cache is the match's own (a boxing
    /// search of the same pair keeps another).
    #[test]
    fn dive_search_finds_fits() {
        const SEEDS: u64 = 1_024;
        let root = std::env::temp_dir().join(format!("bf-app-dive-search-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&root);
        let config = EngineConfig {
            workers: 4,
            paths: Paths::under(&root),
            clip: None,
            search_limit: Some(SEEDS),
            search_stop: None,
        };
        let engine = spawn(Arc::new(|| {}), config.clone());
        let d = dive(Kind::Squads);
        // the desk's own filters: a Stage Dive's lead rule is in its beat sheet, not the lead-change filter
        let filters = FilterSpec::default();
        engine.send(Command::StartSearch {
            r#gen: 4,
            draft: d.clone(),
            filters: filters.clone(),
        });
        let ended = |e: &Event| matches!(e, Event::Shortlist { list, .. } if list.state != SearchState::Searching);
        let Event::Shortlist { r#gen, list } = wait_for(&engine, 300.0, |e| {
            assert!(!matches!(e, Event::Problem { .. }), "{e:?}");
            ended(e)
        }) else {
            unreachable!()
        };
        eprintln!("dive search: {} fits in {} seeds", list.fits_total, list.checked);
        assert_eq!((r#gen, list.checked, list.state), (4, SEEDS, SearchState::Stopped));
        assert!(list.fits_total > 0, "no fit in {SEEDS} seeds");
        assert!(!list.rows.is_empty());
        let s = seeded(&d).unwrap();
        for row in &list.rows {
            assert!(row.fits, "{row:?}");
            let c = (s.fight)(row.seed).unwrap();
            assert!(c.verdict.fits && c.verdict.score == row.score, "{row:?}");
            assert!((49.0..=53.0).contains(&row.t_ko.unwrap()), "{row:?}");
        }
        // the cache is kept under the match's own key
        let dir = config.paths.shortlists();
        let cached = crate::store::shortlist_cache::load_shortlist(&dir, crate::engine::search::APP_VERSION, &s.key);
        assert_eq!(cached.map(|c| c.next_seed), Some(SEEDS + 1));
        let boxing = any_seeded(&starting_draft(), &FilterSpec::default()).unwrap().key;
        assert!(
            crate::store::shortlist_cache::load_shortlist(&dir, crate::engine::search::APP_VERSION, &boxing).is_none()
        );
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }

    /// Ruling 71: the desk's lead-change filter does not apply to a Stage Dive (LC4 in its beat sheet is its lead
    /// rule). A Free For All has no lead, so with the desk's own filters its Find fights still shows its fits.
    #[test]
    fn a_free_for_all_shows_its_fits_through_the_desks_filters() {
        const SEEDS: u64 = 1_024;
        let root = std::env::temp_dir().join(format!("bf-app-dive-ffa-{}", std::process::id()));
        _ = std::fs::remove_dir_all(&root);
        let config = EngineConfig {
            workers: 4,
            paths: Paths::under(&root),
            clip: None,
            search_limit: Some(SEEDS),
            search_stop: None,
        };
        let engine = spawn(Arc::new(|| {}), config);
        let mut d = dive(Kind::FreeForAll);
        d.dive.players = 4;
        d.dive.start = Start::Ring;
        d.dive.places = ["OBOE", "TUBA"]
            .map(|n| Place {
                name: Some(n.to_string()),
                locked: false,
            })
            .to_vec();
        engine.send(Command::StartSearch {
            r#gen: 2,
            draft: d.clone(),
            filters: FilterSpec::default(),
        });
        let ended = |e: &Event| matches!(e, Event::Shortlist { list, .. } if list.state != SearchState::Searching);
        let Event::Shortlist { list, .. } = wait_for(&engine, 300.0, |e| {
            assert!(!matches!(e, Event::Problem { .. }), "{e:?}");
            ended(e)
        }) else {
            unreachable!()
        };
        assert!(list.fits_total > 0, "no fit in {SEEDS} seeds");
        assert!(!list.rows.is_empty(), "the desk's filters hide the Free For All's fits");
        assert!(
            list.rows.iter().all(|r| r.fits && r.lead_changes == 0),
            "{:?}",
            list.rows
        );
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
    }

    /// Ruling 71: a squads stomp (fewer than two lead changes) that fits Stage Dive's beat sheet is kept by the desk's
    /// own filters; boxing's filtering of the same fight would hide it.
    #[test]
    fn a_squads_stomp_is_kept() {
        let s = seeded(&dive(Kind::Squads)).expect("searchable");
        assert_eq!(s.game, Game::StageDive);
        let stomp = (1..=2_048)
            .map(|seed| (s.fight)(seed).expect("fought"))
            .find(|c| c.verdict.fits && c.story.lead_changes < 2)
            .expect("a stomp that fits");
        let desk = FilterSpec::default();
        let kept = rows(
            std::slice::from_ref(&stomp),
            &applied(&desk, s.game),
            s.t_fight,
            s.hp_x,
            s.game,
        );
        assert_eq!(kept.iter().map(|r| r.seed).collect::<Vec<_>>(), [stomp.seed]);
        assert!(rows(&[stomp], &applied(&desk, Game::Boxing), s.t_fight, s.hp_x, s.game).is_empty());
    }

    /// A Stage Dive's fight is Stage Dive's own: the seed asked for, judged against its beat sheet; the fight starts
    /// at turn 1, a bar in.
    #[test]
    fn a_seed_is_a_stage_dive_match() {
        let d = dive(Kind::Duel);
        let s = seeded(&d).expect("searchable");
        let c = (s.fight)(11).expect("fought");
        assert_eq!(c.seed, 11);
        let ff = convert::fight_file(&d).unwrap();
        let setup = Setup::from_fight_file(&ff, 11).unwrap();
        assert_eq!(c, fight_dive(&setup, &DiveSheet::new()).unwrap());
        assert!((s.t_fight - setup.clock.bar).abs() < 1e-9, "{}", s.t_fight);
        // a place that says Add is words
        let Err(words) = seeded(&dive(Kind::Pairs)) else {
            panic!("a place says Add");
        };
        assert!(words.contains("pick a fighter where it says Add"), "{words}");
    }

    /// The first `want` fits of `draft`'s search (seeds from 1, `workers` threads), as the cards show them.
    fn first_fits(draft: &Draft, want: usize) -> Vec<crate::model::story::StoryView> {
        let s = any_seeded(draft, &FilterSpec::default()).expect("searchable");
        let mut fits = Vec::new();
        let mut from = 1u64;
        const CHUNK: u64 = 64;
        while fits.len() < want && from < 16_000 {
            let found: Vec<Vec<bf_story::Candidate>> = std::thread::scope(|scope| {
                let jobs: Vec<_> = (0..4u64)
                    .map(|w| {
                        let s = &s;
                        scope.spawn(move || {
                            let seeds = from + w * CHUNK..from + (w + 1) * CHUNK;
                            seeds.filter_map(|seed| (s.fight)(seed).ok()).collect()
                        })
                    })
                    .collect();
                jobs.into_iter().map(|j| j.join().expect("a worker")).collect()
            });
            let views = found
                .into_iter()
                .flatten()
                .filter(|c| c.verdict.fits)
                .map(|c| crate::engine::search::story_view(&c, s.t_fight, s.hp_x, s.game));
            fits.extend(views);
            from += 4 * CHUNK;
        }
        fits.truncate(want);
        fits
    }

    /// The report behind [`crate::model::story::DIVE_BACK_AND_FORTH`] (Task 23): each tag's share of 300 found fits
    /// for boxing and for Stage Dive (squads of three, the desk's default), over the first six kit pairs (boxing as
    /// their fight files have them, handicaps included) with 50 fits in each game in 16 000 seeds, 50 fits each, and
    /// the share Back and forth would have at each count. The count is the one whose share is nearest boxing's.
    #[test]
    #[ignore = "a report: cargo test --release -p bf-app --lib tag_shares_report -- --ignored --nocapture"]
    fn tag_shares_report() {
        use crate::model::story::{StoryView, tags, tags_for};
        let mut found: [Vec<StoryView>; 2] = [Vec::new(), Vec::new()];
        let mut pairs = Vec::new();
        for (_, ff) in bf_content::kit_pair_fights() {
            if pairs.len() == 6 {
                break;
            }
            let boxing = crate::engine::convert::draft_of(ff, &ff.to_toml());
            let mut dive = boxing.clone();
            dive.game = Game::StageDive;
            dive.dive.kind = Kind::Squads;
            let fits = [first_fits(&boxing, 50), first_fits(&dive, 50)];
            if fits.iter().any(|f| f.len() < 50) {
                println!(
                    "left out {:?}: {} and {} fits",
                    boxing.fighters,
                    fits[0].len(),
                    fits[1].len()
                );
                continue;
            }
            pairs.push(boxing.fighters.join(" vs "));
            for (all, f) in found.iter_mut().zip(fits) {
                all.extend(f);
            }
        }
        for (game, all) in [Game::Boxing, Game::StageDive].into_iter().zip(&found) {
            let n = all.len() as f64;
            println!("{game:?}: {} fits over {pairs:?}", all.len());
            for &tag in tags_for(game) {
                let k = all.iter().filter(|s| tags(s).contains(&tag)).count();
                println!("  {:<18} {:5.1} %", tag.words(), 100.0 * k as f64 / n);
            }
            for count in 1..=6 {
                let k = all.iter().filter(|s| s.lead_changes >= count).count();
                println!("  {count}+ lead changes   {:5.1} %", 100.0 * k as f64 / n);
            }
        }
    }
}
