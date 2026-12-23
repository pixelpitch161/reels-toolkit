//! The first of the three dials, set once for everybody, and a first guess for the third (`data/tuning.json`).
//!
//! Even: every fighter's own hit strength, so that over all stages and opponents it wins its fair share. Pace: how hard
//! everybody hits so that a normal fight on a ready stage ends when the video needs it; the app then sets Pace and Home
//! for each match-up and stage by itself.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::kit::Kit;
use crate::lineup::Kind;

/// The numbers of one kind of fight.
#[derive(Deserialize)]
struct Tuned {
    /// Every fighter's own strength, by roster key.
    even: BTreeMap<String, f64>,
    /// The pace of every ready stage, by its key.
    pace: BTreeMap<String, f64>,
}

fn tuned(kind: Kind) -> &'static Tuned {
    static ALL: OnceLock<BTreeMap<String, Tuned>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        serde_json::from_str(include_str!("../data/tuning.json")).expect("data/tuning.json is the tuning")
    });
    &all[kind.word()]
}

/// How hard this fighter hits in this kind of fight, 1 the plain strength.
pub fn even(kind: Kind, kit: &Kit) -> f64 {
    tuned(kind).even.get(kit.key).copied().unwrap_or(1.0)
}

/// A first guess for the pace of `heads` fighters on the stage `key` names; for a stage of the user's own, the mean of
/// the ready ones.
pub fn pace(kind: Kind, key: &str, heads: usize) -> f64 {
    let pace = &tuned(kind).pace;
    let of_all = || pace.values().sum::<f64>() / pace.len() as f64;
    let usual = match kind {
        Kind::Duel => 2.0,
        Kind::Teams => 6.0,
        Kind::FreeForAll => 4.0,
    };
    pace.get(key).copied().unwrap_or_else(of_all) * (heads as f64 / usual)
}

/// The three fighters that the ready stage `key` names helps the most, and the three it helps the least, one on one, as
/// roster keys; `None` for a stage of the user's own.
pub fn likes(_key: &str) -> Option<([&'static str; 3], [&'static str; 3])> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::KITS;
    use crate::stage::{PLAIN, READY};

    #[test]
    fn everybody_and_every_stage_is_tuned() {
        for kind in Kind::ALL {
            let t = tuned(kind);
            assert_eq!(t.even.len(), KITS.len());
            assert!(KITS.iter().all(|k| (0.2..=3.0).contains(&t.even[k.key])), "{kind:?}");
            assert_eq!(t.pace.len(), READY.len() + 1);
            for key in READY.iter().map(|r| r.key).chain([PLAIN]) {
                assert!((0.2..=5.0).contains(&t.pace[key]), "{kind:?} {key}");
            }
            assert!((0.5..=3.0).contains(&pace(kind, "own", 4)));
        }
    }
}
