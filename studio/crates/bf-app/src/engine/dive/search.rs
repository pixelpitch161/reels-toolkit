//! A Stage Dive's seeds for Find fights and the finder: each seed's match played from the draft's fight file and
//! judged against Stage Dive's beat sheet (`bf_story::fight_dive`, `DiveSheet`), for `bf_story::search_by`. The
//! cache's key is the fight file's search key, which for a Stage Dive holds the game and the match (kind, sides,
//! stage, start, squares), so the caches of two games or two matches of one pair never mix.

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
        fight: Box::new(move |seed| fight_dive(&setup.with_seed(seed), &sheet)),
    })
}

#[cfg(test)]
mod tests {
    use bf_core::fightfile::Game;

    use std::sync::Arc;

    use super::*;
    use crate::engine::search::seeded as any_seeded;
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
        any_seeded(d).map(|s| s.key).expect("searchable")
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
        // the lead-change filter is boxing's wish: a Stage Dive's lead rule is in its beat sheet
        let filters = FilterSpec {
            min_lead_changes: 0,
            ..FilterSpec::default()
        };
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
        let boxing = any_seeded(&starting_draft()).unwrap().key;
        assert!(
            crate::store::shortlist_cache::load_shortlist(&dir, crate::engine::search::APP_VERSION, &boxing).is_none()
        );
        engine.send(Command::Shutdown);
        drop(engine);
        _ = std::fs::remove_dir_all(&root);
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
}
