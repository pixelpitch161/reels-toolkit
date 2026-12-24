//! Bar Fight, the Studio's second game (`docs/studio/2026-12-17-bar-fight-design.md`): teams of 1 to 4 balls of one
//! instrument a side trade two-bar turns of shots on a page of music until one side's last ball pops.
//!
//! The engine turns a fight file (its `game = "bar_fight"` and `[bar_fight]` settings,
//! [`bf_core::fightfile::BarSettings`]) and a seed into a match ([`Setup::from_fight_file`], then [`run`]), its
//! record ([`Match`]), the same match for the same file and seed bit for bit, as `bf-sim` does for boxing. Of the
//! Studio's crates it depends only on `bf-core`, as `bf-sim` does: every random draw comes from
//! `bf_core::rng::Generator` and every transcendental from `bf_core::dmath`.

use serde::{Deserialize, Serialize};

pub mod brain;
pub mod cues;
pub mod flight;
mod geom;
pub mod kit;
pub mod moments;
pub mod page;
pub mod play;
pub mod read;
pub mod record;
pub mod setup;
pub mod shot;
pub mod special;
mod table;
#[cfg(test)]
mod testing;
pub mod time;
pub mod world;

pub use moments::Moments;
pub use play::{TEAM, run, scale};
pub use read::{Blow, Fired, How};
pub use record::{Aim, BallInfo, Bite, Chord, Hit, HitKind, Knock, Mark, Match, Play, Status, Turn, Unlock, Write};
pub use setup::{BarError, Setup};

/// A side of a Bar Fight: A is the left fighter (the fight file's first, `fighters[0]`), floating in the page's left
/// half; B the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Side {
    A,
    B,
}

impl Side {
    /// The other side.
    pub fn other(self) -> Side {
        match self {
            Side::A => Side::B,
            Side::B => Side::A,
        }
    }

    /// The side's place in a pair of per-side values, as its fighter's in `fighters`: A 0, B 1.
    pub fn index(self) -> usize {
        match self {
            Side::A => 0,
            Side::B => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A is the left fighter (`fighters[0]`), B the right; each is the other's other.
    #[test]
    fn side_other_and_index() {
        assert_eq!((Side::A.other(), Side::B.other()), (Side::B, Side::A));
        assert_eq!((Side::A.index(), Side::B.index()), (0, 1));
    }
}
