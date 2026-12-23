//! The one tune of the fight: the prelude (a rondeau) of Marc-Antoine Charpentier's *Te Deum* (1690s, public domain), the
//! fanfare everybody knows. Written from memory and checked against nothing:
//!
//! > sol, do do re mi do sol' mi fa sol' fa mi re mi fa re | sol, do do re mi do sol' mi fa sol' fa **mi re DO**
//!
//! It comes in bites of three notes, ta, ta, TAAA ([`BITES`]); the last three are kept for the crown ([`LAST`]). A fight has
//! its own chords, so a bite is moved to the one it is played on: its TAAA is always a tone of that chord (do is a root, mi a
//! third, fa the root of the chord the old tune has there too), and the two small notes stand as many steps of the scale from
//! it as in the tune ([`fitted`]). So it keeps its shape in every key and mode, and nothing in it clashes.

use bf_core::harmony::{Harmony, HarmonyError};

/// Three notes of the tune.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Bite {
    /// Its notes, for whoever reads this.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(super) names: [&'static str; 3],
    /// How many steps of the scale over the third note the first two are.
    small: [i32; 2],
    /// Which tone of the chord the third note is (0 its root, 1 its third, 2 its fifth), and how many half steps over do it is
    /// looked for.
    tone: usize,
    over: i32,
}

const fn bite(names: [&'static str; 3], small: [i32; 2], tone: usize, over: i32) -> Bite {
    Bite {
        names,
        small,
        tone,
        over,
    }
}

/// The tune up to its last three notes.
pub(super) const BITES: [Bite; 9] = [
    bite(["sol,", "do", "DO"], [-3, 0], 0, 0),
    bite(["re", "mi", "DO"], [1, 2], 0, 0),
    bite(["sol'", "mi", "FA"], [1, -1], 0, 5),
    bite(["sol'", "fa", "MI"], [2, 1], 1, 4),
    bite(["re", "mi", "FA"], [-2, -1], 0, 5),
    bite(["re", "sol,", "DO"], [1, -3], 0, 0),
    bite(["do", "re", "MI"], [-2, -1], 1, 4),
    bite(["do", "sol'", "MI"], [-2, 2], 1, 4),
    bite(["fa", "sol'", "FA"], [0, 1], 0, 5),
];

/// The last three: the giant gloves have them, or nobody. (Not down where three more trumpets have no room under DO.)
pub(super) const LAST: Bite = bite(["mi", "re", "DO"], [2, 1], 0, 3);

/// Where do is looked for: the middle of the trumpet.
const DO: i32 = 67;

/// Bite `i` of the tune, which goes round when it is over.
pub(super) fn next(i: usize) -> &'static Bite {
    &BITES[i % BITES.len()]
}

/// The seven tones of the fight's scale over `chord`, the chord's own among them (a scale of fewer tones is filled up to the
/// minor or the major one).
fn scale(h: &Harmony, chord: &str) -> Result<Vec<i32>, HarmonyError> {
    let steps: Vec<i32> = if h.scale.len() == 7 {
        h.scale.clone()
    } else if h.scale.contains(&3) && !h.scale.contains(&4) {
        vec![0, 2, 3, 5, 7, 8, 10]
    } else {
        vec![0, 2, 4, 5, 7, 9, 11]
    };
    let mut pcs: Vec<i32> = steps.iter().map(|s| (h.key_pc + s).rem_euclid(12)).collect();
    let tones = h.chord_pcs(chord)?;
    for &c in tones {
        if pcs.contains(&c) {
            continue;
        }
        // (the step beside it that is no tone of the chord gives way to it)
        let beside = [c - 1, c + 1]
            .map(|p| p.rem_euclid(12))
            .into_iter()
            .find(|p| pcs.contains(p) && !tones.contains(p));
        match beside.and_then(|b| pcs.iter().position(|p| *p == b)) {
            Some(j) => pcs[j] = c,
            None => pcs.push(c),
        }
    }
    pcs.sort_unstable();
    pcs.dedup();
    Ok(pcs)
}

/// The tone of `chord` nearest to `want` (the lower of two as near): tone `which` of it, or any.
pub(super) fn tone(h: &Harmony, chord: &str, which: Option<usize>, want: i32) -> Result<i32, HarmonyError> {
    let pcs = h.chord_pcs(chord)?;
    // (root, third and fifth: a seventh leans, and nothing here ends on one)
    let own: Vec<i32> = match which.and_then(|j| pcs.get(j)) {
        Some(p) => vec![*p],
        None => pcs.iter().take(3).copied().collect(),
    };
    Ok((want - 6..=want + 6)
        .filter(|m| own.contains(&m.rem_euclid(12)))
        .min_by_key(|m| (2 * (m - want).abs(), *m))
        .unwrap_or(want))
}

/// `m` if it is a step of the scale over `chord` (a tune has steps between the tones of its chords); if not, the nearest one
/// that is still on the same side of the big note `last`.
fn eased(h: &Harmony, chord: &str, m: i32, last: i32) -> Result<i32, HarmonyError> {
    let pcs = scale(h, chord)?;
    Ok((m - 2..=m + 2)
        .filter(|v| pcs.contains(&v.rem_euclid(12)) && (v - last).signum() == (m - last).signum())
        .min_by_key(|v| (2 * (v - m).abs(), *v))
        .unwrap_or(m))
}

/// The three notes of `b` on the chord `on` of its last note, the two small ones on the chords `under` them.
pub(super) fn fitted(h: &Harmony, b: &Bite, under: [&str; 2], on: &str) -> Result<[i32; 3], HarmonyError> {
    let last = tone(h, on, Some(b.tone), DO + b.over)?;
    let pcs = scale(h, on)?;
    let steps = |n: i32| -> i32 {
        let (mut m, way) = (last, n.signum());
        for _ in 0..n.abs() {
            m += way;
            while !pcs.contains(&m.rem_euclid(12)) {
                m += way;
            }
        }
        m
    };
    let [a, c] = b.small.map(steps);
    Ok([eased(h, under[0], a, last)?, eased(h, under[1], c, last)?, last])
}
