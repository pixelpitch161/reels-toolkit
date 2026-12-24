//! What a fighter brings: its size, how far it walks and reaches, and its ability and three specials by name.
//!
//! The 49 rows are in [`crate::kits`]; the rules behind the names are in `moves`.

use serde::{Deserialize, Serialize};

pub use crate::fighters::{KITS, has_new_moves};

/// How big the real instrument is; it changes how far a push sends it.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Size {
    /// Flies one square further.
    Light,
    /// Flies as far as it is pushed.
    Medium,
    /// Flies one square less, but at least one.
    Heavy,
}

/// Which of its four moves a fighter plays.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Slot {
    /// Its own ability.
    Ability,
    /// From 0:12, again after three of its turns.
    Lv2,
    /// From 0:24, again after three of its turns.
    Lv3,
    /// Once, at 300 health or less.
    Low,
}

impl Slot {
    /// All four, in the order of [`Kit::moves`].
    pub const ALL: [Slot; 4] = [Slot::Ability, Slot::Lv2, Slot::Lv3, Slot::Low];

    /// Whether it is one of the three specials.
    pub const fn special(self) -> bool {
        !matches!(self, Slot::Ability)
    }

    /// How the top bar names it (nothing for the ability).
    pub const fn word(self) -> &'static str {
        match self {
            Slot::Ability => "",
            Slot::Lv2 => "LV2",
            Slot::Lv3 => "LV3",
            Slot::Low => "LOW",
        }
    }
}

/// One move by name, as the desk and the wall say it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    /// Its name.
    pub name: &'static str,
    /// What it does, in the words of the Moves table.
    pub say: &'static str,
    /// Whether its hits lead up to the big beat, so the fighter doesn't walk first.
    pub still: bool,
    /// Whether it protects or helps its own side along with the fighter's ability, so it needs nobody in reach.
    pub guard: bool,
}

impl Move {
    pub(crate) const fn new(name: &'static str, say: &'static str) -> Move {
        Move {
            name,
            say,
            still: false,
            guard: false,
        }
    }

    pub(crate) const fn still(self) -> Move {
        Move { still: true, ..self }
    }

    pub(crate) const fn guard(self) -> Move {
        Move { guard: true, ..self }
    }
}

/// One fighter's kit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kit {
    /// Its roster key.
    pub key: &'static str,
    /// Its size.
    pub size: Size,
    /// How many squares away its ability reaches (9: the whole stage).
    pub reach: u8,
    /// How many squares it walks at most.
    pub walk: u8,
    /// Whether it walks right through other fighters.
    pub ghost: bool,
    /// Its ability, LV2, LV3 and LOW.
    pub moves: [Move; 4],
}

impl Kit {
    /// Its move in `slot`.
    pub fn mv(&self, slot: Slot) -> &Move {
        &self.moves[slot as usize]
    }
}

/// The place in [`KITS`] of a roster key's kit, if that fighter has Stage Dive moves.
pub fn kit_at(key: &str) -> Option<usize> {
    KITS.iter().position(|k| k.key == key)
}

/// The kit of a roster key, if that fighter has Stage Dive moves.
pub fn kit(key: &str) -> Option<&'static Kit> {
    kit_at(key).map(|i| &KITS[i])
}

/// The refusal for a fighter without moves here, by its shown name.
pub fn no_moves(key: &str) -> String {
    format!("{} has no Stage Dive moves yet", bf_core::roster::shown_name(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn forty_nine_kits_with_their_own_names() {
        assert_eq!(KITS.iter().map(|k| k.key).collect::<BTreeSet<_>>().len(), 49);
        for k in &KITS {
            assert_eq!(kit(k.key).map(|x| x.key), Some(k.key));
            for slot in Slot::ALL {
                let m = k.mv(slot);
                assert!(!m.name.is_empty() && m.say.ends_with('.'), "{} {slot:?}", k.key);
                assert_eq!(m.name.to_uppercase() == m.name, slot.special(), "{}", m.name);
            }
        }
        assert_eq!(kit("VOICE"), None);
    }

    /// The parts of a line of a CSV file.
    fn parts(line: &str) -> Vec<String> {
        let (mut all, mut now, mut quoted) = (Vec::new(), String::new(), false);
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '"' if quoted && chars.peek() == Some(&'"') => now.extend(chars.next()),
                '"' => quoted = !quoted,
                ',' if !quoted => all.push(std::mem::take(&mut now)),
                c => now.push(c),
            }
        }
        all.push(now);
        all
    }

    /// Everybody's new moves are those Aedan approved, word for word (`docs/studio/stage-dive/moves.csv`).
    #[test]
    fn the_moves_are_the_approved_ones() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../docs/studio/stage-dive/moves.csv");
        let table = std::fs::read_to_string(path).expect("the approved moves");
        let rows: Vec<Vec<String>> = table.lines().skip(1).map(parts).collect();
        assert_eq!(rows.len(), 4 * KITS.len());
        for (k, four) in KITS.iter().zip(rows.chunks(4)) {
            for (slot, row) in Slot::ALL.into_iter().zip(four) {
                let m = k.mv(slot);
                let approved = (m.name, m.say) == (row[4].as_str(), row[5].as_str());
                assert!(approved || crate::fighters::moves(k.key).is_none(), "{}: {m:?}", k.key);
                let (size, walk) = (format!("{:?}", k.size).to_lowercase(), k.walk.to_string());
                assert_eq!((&size, &walk), (&row[1], &row[2]), "{}", k.key);
            }
        }
    }

    #[test]
    fn sizes_and_walks_of_the_design() {
        let count = |s| KITS.iter().filter(|k| k.size == s).count();
        assert_eq!(
            (count(Size::Light), count(Size::Medium), count(Size::Heavy)),
            (13, 19, 17)
        );
        let odd: Vec<_> = KITS
            .iter()
            .filter(|k| k.walk != 3)
            .map(|k| (k.key, k.walk, k.ghost))
            .collect();
        assert_eq!(odd, [("BASSOON", 5, true), ("OCTOBASS", 2, false)]);
        // (who has its new moves says that with them)
        let mut still = KITS.iter().flat_map(|k| k.moves.iter().filter(|m| m.still));
        assert!(still.all(|m| ["MELODY AT LAST", "TAPPING", "1812 OVERTURE"].contains(&m.name)));
    }
}
