//! The numbers that make fights fair and punctual before anybody looks at a match-up (`data/tuning.json`, which
//! `examples/tune.rs` writes from some hundred thousand test fights).
//!
//! Even: every fighter's own hit strength, so that over all stages and opponents it wins its fair share. Pace: how hard
//! everybody hits so that a normal fight ends when the video needs it. Both depend on the number of fighters: a move
//! that hits everybody is worth more in a 4 v 4 than in a 2 v 2. For one match-up on one stage this is only the first
//! guess; [`crate::dial`] sets Pace and Home for it.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use bf_core::dmath;
use serde::Deserialize;

use crate::clock::{Clock, KO_WINDOW};
use crate::kit::Kit;
use crate::lineup::Kind;
use crate::stage::{plain, ready};

/// The numbers of one kind of fight for one number of fighters.
#[derive(Deserialize)]
struct Tuned {
    /// Every fighter's own strength, by roster key.
    even: BTreeMap<String, f64>,
    /// How many times the pace it takes when all fighters are this one.
    slow: BTreeMap<String, f64>,
    /// The pace at 118 bpm of every stage that is large enough, by its key.
    pace: BTreeMap<String, f64>,
}

/// The whole file.
#[derive(Deserialize)]
struct File {
    /// By the kind's word and the number of fighters.
    numbers: BTreeMap<String, BTreeMap<usize, Tuned>>,
    /// For every stage the three fighters it helps the most and the three it helps the least.
    likes: BTreeMap<String, [[String; 3]; 2]>,
}

fn file() -> &'static File {
    static FILE: OnceLock<File> = OnceLock::new();
    FILE.get_or_init(|| {
        serde_json::from_str(include_str!("../data/tuning.json")).expect("data/tuning.json is the tuning")
    })
}

fn tuned(kind: Kind, heads: usize) -> &'static Tuned {
    file().numbers[kind.word()]
        .get(&heads)
        .expect("a number of fighters this kind of fight has")
}

/// How many fighters there can be in this kind of fight.
pub fn heads(kind: Kind) -> &'static [usize] {
    match kind {
        Kind::Duel => &[2],
        Kind::Teams => &[4, 6, 8],
        Kind::FreeForAll => &[3, 4, 5, 6],
    }
}

/// How hard this fighter hits in this kind of fight with `heads` fighters, 1 the plain strength.
pub fn even(kind: Kind, heads: usize, kit: &Kit) -> f64 {
    tuned(kind, heads).even.get(kit.key).copied().unwrap_or(1.0)
}

/// How many times the usual pace it takes when all `heads` fighters are this one: more for one whose moves take less
/// than an average hit's worth, or give health back.
pub fn slow(kind: Kind, heads: usize, kit: &Kit) -> f64 {
    tuned(kind, heads).slow.get(kit.key).copied().unwrap_or(1.0)
}

/// A first guess for the pace of `heads` fighters at 118 bpm on the stage `key` names. For a stage of the user's own
/// that of a middling one; [`pace_by_size`] knows better.
pub fn pace(kind: Kind, key: &str, heads: usize) -> f64 {
    let known = tuned(kind, heads).pace.get(key).copied();
    known.unwrap_or_else(|| pace_by_size(kind, 36, heads))
}

/// The same for a stage of the user's own with so many squares: on the line through the ready stages.
pub fn pace_by_size(kind: Kind, squares: usize, heads: usize) -> f64 {
    let size = |key: &str| match ready(key) {
        Some(r) => r.map().squares().len(),
        None => usize::from(plain(heads)).pow(2),
    };
    let point = |(key, &pace): (&String, &f64)| (dmath::ln(size(key) as f64), dmath::ln(pace));
    let points: Vec<(f64, f64)> = tuned(kind, heads).pace.iter().map(point).collect();
    let mean = |list: &dyn Fn(&(f64, f64)) -> f64| points.iter().map(list).sum::<f64>() / points.len() as f64;
    let (x, y) = (mean(&|p| p.0), mean(&|p| p.1));
    let rise = mean(&|p| (p.0 - x) * (p.1 - y)) / mean(&|p| (p.0 - x) * (p.0 - x));
    // (the ready ones have 16 to 70 squares, and nothing is known beyond)
    dmath::exp(y + rise * (dmath::ln(squares.clamp(16, 70) as f64) - x))
}

/// What a pace at 118 bpm is at this clock's tempo: a slower song has fewer turns, so every hit has to do more.
pub fn at_tempo(clock: &Clock) -> f64 {
    let turns = |clock: &Clock| (KO_WINDOW.0 + KO_WINDOW.1) / 2.0 / clock.bar - 1.0;
    dmath::pow(turns(&Clock::of_tempo(118.0)) / turns(clock), 1.08)
}

/// The three fighters that the ready stage (or the plain square) `key` names helps the most, and the three it helps the
/// least, one on one, as roster keys. `None` for a stage of the user's own.
pub fn likes(key: &str) -> Option<([&'static str; 3], [&'static str; 3])> {
    let [most, least] = file().likes.get(key)?;
    let names = |list: &'static [String; 3]| [0, 1, 2].map(|i| list[i].as_str());
    Some((names(most), names(least)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::{KITS, kit};
    use crate::stage::{PLAIN, READY};

    #[test]
    fn everybody_and_every_stage_is_tuned() {
        for kind in Kind::ALL {
            for &heads in super::heads(kind) {
                let t = tuned(kind, heads);
                assert_eq!((t.even.len(), t.slow.len()), (KITS.len(), KITS.len()));
                for k in KITS {
                    assert!((0.2..=3.0).contains(&t.even[k.key]), "{kind:?} {heads} {}", k.key);
                    assert!((0.3..=12.0).contains(&t.slow[k.key]), "{kind:?} {heads} {}", k.key);
                }
                let fit = READY.iter().filter(|r| r.map().check(heads).is_ok());
                for key in fit.map(|r| r.key).chain([PLAIN]) {
                    assert!((0.3..=4.0).contains(&t.pace[key]), "{kind:?} {heads} {key}");
                }
            }
        }
    }

    #[test]
    fn a_stage_of_ones_own_gets_its_pace_from_its_size() {
        let (small, large) = (pace_by_size(Kind::Teams, 20, 4), pace_by_size(Kind::Teams, 60, 4));
        let ready = [pace(Kind::Teams, "club", 4), pace(Kind::Teams, "field", 4)];
        assert!(small < large, "{small} {large}");
        assert!(
            ready[0] * 0.8 < small && large < ready[1] * 1.25,
            "{small} {large} {ready:?}"
        );
        assert!((pace(Kind::Teams, "own", 4) - pace_by_size(Kind::Teams, 36, 4)).abs() < 1e-12);
    }

    #[test]
    fn a_slow_song_hits_harder() {
        let at = |bpm: f64| at_tempo(&Clock::of_tempo(bpm));
        assert!(at(94.0) > 1.2 && (at(118.0) - 1.0).abs() < 1e-12 && at(173.0) < 0.8);
    }

    #[test]
    fn every_stage_of_the_app_likes_somebody() {
        for key in READY.iter().map(|r| r.key).chain([PLAIN]) {
            let (most, least) = likes(key).expect("a ready stage");
            assert!(most.iter().chain(&least).all(|k| kit(k).is_some()), "{key}");
            assert!(!most.iter().any(|k| least.contains(k)), "{key}");
        }
        assert_eq!(likes("own"), None);
    }
}
