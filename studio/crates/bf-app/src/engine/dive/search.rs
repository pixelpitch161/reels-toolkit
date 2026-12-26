//! A Stage Dive's seeds for Find fights and the finder: each seed's fight played from the draft's fight file and judged
//! by what Find fights asks of it (`bf_story::stage_dive`), for `bf_story::search_by`. The cache's key is the fight
//! file's search key, which holds the match, its stage, its start and its dials.
//!
//! The search keeps every fight in the form all games share; what a card and the timeline tell of a Stage Dive besides
//! ([`Told`]) comes from the fight itself and is kept beside it ([`Tellings`]).

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use bf_core::fightfile::Game;
use bf_dive::play::run;
use bf_dive::setup::Setup;
use bf_story::Candidate;
use bf_story::stage_dive::{Sheet, judge};

use crate::engine::convert;
use crate::engine::search::{Seeded, Shown, search_key};
use crate::model::draft::Draft;
use crate::model::story::Told;

/// The fights of one match, and what they tell.
pub(crate) struct Tellings {
    setup: Setup,
    sheet: Sheet,
    /// The fights that fit, and any others a list has shown, by seed.
    kept: Mutex<BTreeMap<u64, Arc<Told>>>,
}

impl Tellings {
    fn new(setup: Setup) -> Tellings {
        Tellings {
            setup,
            sheet: Sheet::new(),
            kept: Mutex::default(),
        }
    }

    fn keep(&self, seed: u64, told: Arc<Told>) {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        kept.insert(seed, told);
    }

    /// The fight of `seed`, judged.
    fn judged(&self, seed: u64) -> Candidate {
        let m = run(&self.setup.with_seed(seed));
        let candidate = judge(&m, &self.sheet);
        if candidate.verdict.fits {
            self.keep(seed, Arc::new(Told::of(&m)));
        }
        candidate
    }

    /// What the fight of `seed` tells: it is played again (a millisecond or two) when that isn't kept.
    pub(crate) fn of(&self, seed: u64) -> Arc<Told> {
        let kept = self
            .kept
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&seed)
            .cloned();
        kept.unwrap_or_else(|| {
            let told = Arc::new(Told::of(&run(&self.setup.with_seed(seed))));
            self.keep(seed, told.clone());
            told
        })
    }
}

/// The draft's Stage Dive as the search fights it: its key, when the fight starts (turn 1's start, after the line-up
/// card), its fights and what they tell; or why it cannot be searched, in words.
pub(crate) fn seeded(draft: &Draft) -> Result<Seeded, String> {
    let ff = convert::fight_file(draft)?;
    let setup = super::setup_of(draft)?;
    let t_fight = setup.clock.t_start(1);
    let told = Arc::new(Tellings::new(setup));
    let fights = told.clone();
    Ok(Seeded {
        key: search_key(&ff),
        fight: Box::new(move |seed| Ok(fights.judged(seed))),
        shown: Shown {
            t_fight,
            hp_x: 1.0,
            game: Game::StageDive,
            fighters: draft.fighters.clone(),
            told: Some(told),
        },
    })
}

#[cfg(test)]
mod tests {
    use bf_dive::lineup::{Kind, Start};

    use super::*;
    use crate::engine::search::{applied, rows, seeded as any_seeded};
    use crate::engine::tests::starting_draft;
    use crate::engine::{EngineConfig, spawn, wait_for};
    use crate::model::shortlist::{FilterSpec, SearchState};
    use crate::model::stages::StageChoice;
    use crate::seam::{Command, Event};
    use crate::store::Paths;

    /// The starting pair in a fight of `kind`, a Free For All with an oboe and a tuba.
    fn dive(kind: Kind) -> Draft {
        let mut d = starting_draft();
        d.game = Game::StageDive;
        d.dive.kind = kind;
        d.dive.others = ["OBOE", "TUBA"].map(String::from).to_vec();
        d.dive.settle(1);
        d
    }

    fn key(d: &Draft) -> String {
        any_seeded(d, &FilterSpec::default())
            .map(|s| s.key)
            .expect("searchable")
    }

    /// Boxing and a Stage Dive of the same pair have search keys of their own, and so has every other match of it: another
    /// kind, number, fighter, stage, start or dial.
    #[test]
    fn the_search_key_holds_the_game_and_the_match() {
        let teams = dive(Kind::Teams);
        assert_eq!(key(&teams), key(&teams.clone()));
        let mut keys = vec![
            key(&starting_draft()),
            key(&teams),
            key(&dive(Kind::Duel)),
            key(&dive(Kind::FreeForAll)),
        ];
        let mut other = |change: &dyn Fn(&mut Draft)| {
            let mut d = teams.clone();
            change(&mut d);
            keys.push(key(&d));
        };
        other(&|d| d.dive.a_side = 4);
        other(&|d| _ = d.dive.put(&mut d.fighters, 1, "OBOE"));
        other(&|d| d.dive.stage = StageChoice::of_key("field"));
        other(&|d| d.dive.start = Start::Wall);
        other(&|d| d.dive.pace = 1.5);
        other(&|d| (d.dive.pace, d.dive.home) = (1.5, vec![0.9, 1.1]));
        let different: std::collections::BTreeSet<&String> = keys.iter().collect();
        assert_eq!(different.len(), keys.len(), "{keys:?}");
    }

    /// Find fights on a Stage Dive desk (the real engine, a small search): every kind's shortlist holds fits, each the
    /// fight of its seed with what it tells, and the cache is the match's own. The desk's lead-change filter doesn't apply.
    #[test]
    fn dive_search_finds_fits() {
        const SEEDS: u64 = 1_024;
        for kind in Kind::ALL {
            let name = format!("bf-app-dive-search-{}-{}", kind.word(), std::process::id());
            let root = std::env::temp_dir().join(name);
            _ = std::fs::remove_dir_all(&root);
            let config = EngineConfig {
                workers: 4,
                paths: Paths::under(&root),
                clip: None,
                search_limit: Some(SEEDS),
                search_stop: None,
            };
            let engine = spawn(Arc::new(|| {}), config.clone());
            let mut d = dive(kind);
            let balance = crate::engine::dive::balance::judge(&d, super::super::balance::Ask::Dial, &|| false);
            d.dive = super::super::balance::with_dials(&d.dive, &balance.expect("dials"));
            engine.send(Command::StartSearch {
                r#gen: 4,
                draft: d.clone(),
                filters: FilterSpec::default(),
            });
            let ended = |e: &Event| matches!(e, Event::Shortlist { list, .. } if list.state != SearchState::Searching);
            let Event::Shortlist { r#gen, list } = wait_for(&engine, 300.0, |e| {
                assert!(!matches!(e, Event::Problem { .. }), "{e:?}");
                ended(e)
            }) else {
                unreachable!()
            };
            assert_eq!((r#gen, list.checked, list.state), (4, SEEDS, SearchState::Stopped));
            assert!(list.fits_total > 0, "{kind:?}: no fit in {SEEDS} seeds");
            assert!(!list.rows.is_empty());
            let s = seeded(&d).unwrap();
            for row in list.rows.iter().take(40) {
                assert!(row.fits, "{row:?}");
                let c = (s.fight)(row.seed).unwrap();
                assert!(c.verdict.fits && c.verdict.score == row.score, "{row:?}");
                assert!((49.0..=53.0).contains(&row.t_ko.unwrap()), "{row:?}");
                let told = row.dive.as_ref().expect("what it tells");
                let m = crate::engine::dive::fight_of(&convert::fight_file(&d).unwrap(), row.seed).unwrap();
                assert_eq!(**told, Told::of(&m), "seed {}", row.seed);
                assert_eq!(told.facts.winner.map(usize::from), row.winner);
            }
            // the cache is kept under the match's own key
            let dir = config.paths.shortlists();
            let cached =
                crate::store::shortlist_cache::load_shortlist(&dir, crate::engine::search::APP_VERSION, &s.key);
            assert_eq!(cached.map(|c| c.next_seed), Some(SEEDS + 1));
            engine.send(Command::Shutdown);
            drop(engine);
            _ = std::fs::remove_dir_all(&root);
        }
    }

    /// A one-sided fight that fits is kept by the desk's own filters; boxing's filtering of it would hide it.
    #[test]
    fn a_stomp_is_kept() {
        let s = seeded(&dive(Kind::Teams)).expect("searchable");
        let stomp = (1..=4_096)
            .map(|seed| (s.fight)(seed).expect("fought"))
            .find(|c| c.verdict.fits && c.story.lead_changes < 2)
            .expect("a stomp that fits");
        let desk = FilterSpec::default();
        let shown = |spec: &FilterSpec| {
            let list = std::slice::from_ref(&stomp);
            rows(list, spec, &s.shown).len()
        };
        assert_eq!(shown(&applied(&desk, s.shown.game)), 1);
        assert_eq!(shown(&applied(&desk, Game::Boxing)), 0);
    }

    /// A Stage Dive's fight starts with its first turn, a bar and a quarter in, and a spot nobody has is words.
    #[test]
    fn a_seed_is_a_stage_dive() {
        let mut d = dive(Kind::Duel);
        let s = seeded(&d).expect("searchable");
        assert_eq!((s.fight)(11).expect("fought").seed, 11);
        let bar = 240.0 / d.tempo_bpm();
        let t_fight = s.shown.t_fight;
        assert!((t_fight - 1.25 * bar).abs() < 1e-6, "{t_fight}");
        d = dive(Kind::FreeForAll);
        d.dive.others.clear();
        let Err(words) = seeded(&d) else {
            panic!("a spot is empty");
        };
        assert_eq!(words, "Pick a fighter for every spot.");
    }
}
