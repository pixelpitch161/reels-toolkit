//! Bar Fight, the Studio's second game (`docs/studio/2026-12-17-bar-fight-design.md`): teams of 1 to 4 balls of one
//! instrument a side trade two-bar turns of shots on a page of music until one side's last ball pops.
//!
//! The engine turns a fight file (its `game = "bar_fight"` and `[bar_fight]` settings,
//! [`bf_core::fightfile::BarSettings`]) and a seed into a match, its turn log, the same match for the same file and
//! seed bit for bit, as `bf-sim` does for boxing. Of the Studio's crates it depends only on `bf-core`, as `bf-sim`
//! does: every random draw comes from `bf_core::rng::Generator` and every transcendental from `bf_core::dmath`.

pub mod time;
