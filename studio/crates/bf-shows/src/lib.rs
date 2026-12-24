//! Bar Fight's shows: how each fighter's four attacks are drawn on the page, a file for each fighter in
//! [`fighters`], drawn with `bf_picture::page::strike`; and the picture of a Bar Fight with its two fighters' shows in
//! it ([`build_bar_picture`]).
//!
//! It is a crate of its own, over the picture and the fighters' content, for one reason: whoever draws a show looks at
//! it again after every change, and a change here rebuilds this small crate alone. `cargo run --profile show -p
//! bf-shows --bin show -- TRUMPET` draws a fighter's four attacks as a sheet; `docs/studio/bar-fight/shows.md` is the
//! guide.

use std::sync::Arc;

use bf_barfight::Match;
use bf_content::{ContentError, build_bar_picture_with};
use bf_core::fightfile::FightFile;
use bf_picture::config::FPS;
use bf_picture::page::BarPicture;
use bf_picture::page::strike::Shows;

pub mod check;
pub mod fighters;
pub mod sheet;
pub mod told;
pub mod turns;
pub mod verbs;

pub use fighters::{SHOWS, show_of};

/// The shows of the match `m`'s two fighters.
pub fn shows(m: &Match) -> Shows {
    Shows(m.names.each_ref().map(|name| show_of(name)))
}

/// The picture of the Bar Fight match `m` (played with `run(.., true)`, so its shots keep their paths) under its
/// fight file `ff`: every frame of its video at 30 fps ([`build_bar_picture_at`] at [`FPS`]).
///
/// # Errors
/// As [`build_bar_picture_with`].
pub fn build_bar_picture(m: Arc<Match>, ff: &FightFile) -> Result<BarPicture, ContentError> {
    build_bar_picture_at(m, ff, FPS)
}

/// The picture of the Bar Fight match `m` under its fight file `ff`, its fighters' attacks drawn by their shows: every
/// frame of its video at `fps` frames a second ([`build_bar_picture_with`]).
///
/// # Errors
/// As [`build_bar_picture_with`].
pub fn build_bar_picture_at(m: Arc<Match>, ff: &FightFile, fps: u32) -> Result<BarPicture, ContentError> {
    let shows = shows(&m);
    build_bar_picture_with(m, ff, fps, shows)
}
